//! Test-only children: the sole executable path is this integration-test executable.
//! No W2 import, path selection, hardware acquisition or arbitrary command passthrough.
#![cfg(all(windows, target_arch = "x86_64", target_env = "msvc"))]
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{DuplicateHandle, GetLastError, FILETIME, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        Memory::{VirtualAlloc, VirtualFree, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_READWRITE},
        Pipes::PeekNamedPipe,
        ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX,
        },
        Threading::{
            GetCurrentProcess, GetExitCodeProcess, GetProcessTimes, WaitForSingleObject,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
        },
        WindowsProgramming::QueryProcessCycleTime,
    },
};

fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}
fn metric(v: u64, unit: &str) -> Value {
    json!({"state": if v == 0 {"returned_zero_semantics_require_review"} else {"returned_nonzero"}, "value":v.to_string(), "unit":unit})
}
fn error() -> Value {
    // SAFETY: called immediately following failed BOOL, no intervening Win32 call.
    let code = unsafe { GetLastError() };
    json!({"state":"native_error", "value":null, "win32_error":code})
}
fn counters(h: HANDLE) -> Value {
    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    // SAFETY: borrowed owned child handle, initialized writable official FILETIME storage.
    let cpu = if unsafe { GetProcessTimes(h, &mut creation, &mut exit, &mut kernel, &mut user) }
        == 0
    {
        error()
    } else {
        json!({"user":metric(ticks(user), "100ns"), "kernel":metric(ticks(kernel), "100ns"),
            "total":nepteer_system_snapshot_resource_harness::combined_cpu(ticks(user),ticks(kernel)).map(|n|metric(n,"100ns")),
            "effective_precision":"unestablished"})
    };
    let mut cycles = 0;
    // SAFETY: borrowed child handle, writable u64.
    let cycles = if unsafe { QueryProcessCycleTime(h, &mut cycles) } == 0 {
        error()
    } else {
        metric(cycles, "cycles")
    };
    // SAFETY: official integer-only repr(C) storage, all-zero initialized.
    let mut mem: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    mem.cb = std::mem::size_of_val(&mem) as u32;
    // SAFETY: EX starts with the base fields; cb describes full allocated writable storage.
    let memory = if unsafe {
        K32GetProcessMemoryInfo(
            h,
            &mut mem as *mut _ as *mut PROCESS_MEMORY_COUNTERS,
            mem.cb,
        )
    } == 0
    {
        error()
    } else {
        json!({"peak_working_set":metric(mem.PeakWorkingSetSize as u64,"bytes"),
            "current_working_set":metric(mem.WorkingSetSize as u64,"bytes"),
            "private_commit":metric(mem.PrivateUsage as u64,"bytes"),
            "peak_private_commit":metric(mem.PeakPagefileUsage as u64,"bytes")})
    };
    json!({"cpu":cpu, "cycles":cycles, "memory":memory})
}

// Fixture allocation owns exactly one bounded VirtualAlloc region; release is observable
// separately from process exit. No memory pressure, trimming or paging manipulation.
struct Region(*mut std::ffi::c_void);
impl Region {
    fn touched() -> Self {
        // SAFETY: 16 MiB private read/write allocation, null desired address.
        let p = unsafe {
            VirtualAlloc(
                std::ptr::null(),
                16 * 1024 * 1024,
                MEM_RESERVE | MEM_COMMIT,
                PAGE_READWRITE,
            )
        };
        assert!(!p.is_null());
        for offset in (0..16 * 1024 * 1024).step_by(4096) {
            // SAFETY: each offset is within allocated writable region; volatile prevents elision.
            unsafe { p.cast::<u8>().add(offset).write_volatile(1) };
        }
        Self(p)
    }
}
impl Drop for Region {
    fn drop(&mut self) {
        // SAFETY: exact allocation base, MEM_RELEASE requires zero size.
        assert_ne!(unsafe { VirtualFree(self.0, 0, MEM_RELEASE) }, 0);
    }
}
fn handshake(label: &str) {
    println!("W31A:{label}");
    std::io::stdout().flush().unwrap();
    let mut ack = String::new();
    std::io::stdin().read_line(&mut ack).unwrap();
    assert_eq!(ack, "continue\n");
}
#[test]
#[ignore = "parent alone executes this bounded test-only child"]
fn fixture_child() {
    let mode = std::env::var("NEPTEER_W31A_FIXTURE").unwrap();
    match mode.as_str() {
        "minimal" => println!("W31A:done"),
        "cpu_short" | "cpu" | "cpu_long" => {
            let iterations = match mode.as_str() {
                "cpu_short" => 1_000_000,
                "cpu" => 20_000_000,
                _ => 100_000_000,
            };
            let mut n = 1u64;
            for i in 0..iterations {
                n = std::hint::black_box(n.wrapping_mul(6364136223846793005).wrapping_add(i));
            }
            println!("W31A:cpu:{n}");
        }
        "memory" => {
            let region = Region::touched();
            handshake("touched");
            drop(region);
            handshake("released");
        }
        "memory_short" => {
            drop(Region::touched());
            println!("W31A:done");
        }
        "stalled_handshake" => {
            // Finite fallback even if the parent fails; never hardware work.
            std::thread::sleep(Duration::from_secs(2));
        }
        "nonzero" => std::process::exit(7),
        _ => panic!("not a reviewed fixture"),
    }
    eprintln!("W31A:stderr");
}

struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        // Only our child, on exceptional fixture failure. No PID lookup/enumeration.
        if self.0.try_wait().ok().flatten().is_none() {
            let _ = self.0.kill();
            // Finite observation, no unbounded wait claimed after TerminateProcess.
            unsafe { WaitForSingleObject(self.0.as_raw_handle() as HANDLE, 5000) };
        }
    }
}
// Test-only anonymous pipes, no descendants or arbitrary child output. Peek before
// reading prevents the old blocking line handshake. Each stream is capped at 4096.
// No hard deadline for an individual Win32 call is claimed.
fn drain_available<T: Read + AsRawHandle>(pipe: &mut T, out: &mut Vec<u8>) -> std::io::Result<()> {
    let mut available = 0;
    // SAFETY: borrowed valid pipe handle, no buffer, writable count.
    let ok = unsafe {
        PeekNamedPipe(
            pipe.as_raw_handle() as HANDLE,
            std::ptr::null_mut(),
            0,
            std::ptr::null_mut(),
            &mut available,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        let error = std::io::Error::last_os_error();
        if error.raw_os_error() == Some(109) {
            return Ok(());
        } // ERROR_BROKEN_PIPE: EOF
        return Err(error);
    }
    let count = usize::try_from(available).unwrap();
    if count > 4096usize.saturating_sub(out.len()) {
        return Err(std::io::Error::other(
            "controlled fixture output cap exceeded",
        ));
    }
    if count != 0 {
        let mut bytes = [0u8; 4096];
        let n = pipe.read(&mut bytes[..count])?;
        out.extend_from_slice(&bytes[..n]);
    }
    Ok(())
}

fn observe(mode: &str) -> Value {
    let start = Instant::now();
    let child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "fixture_child", "--ignored", "--nocapture"])
        .env("NEPTEER_W31A_FIXTURE", mode)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let created_ns = start.elapsed().as_nanos().to_string();
    let mut child = OwnedChild(child);
    let h = child.0.as_raw_handle() as HANDLE;
    let mut stdout = child.0.stdout.take().unwrap();
    let mut stderr_pipe = child.0.stderr.take().unwrap();
    let mut captured = Vec::new();
    let mut stderr = Vec::new();
    let mut in_flight = Vec::new();
    let deadline = start + Duration::from_secs(10);
    let mut next_handshake = 0;
    loop {
        drain_available(&mut stdout, &mut captured).unwrap();
        drain_available(&mut stderr_pipe, &mut stderr).unwrap();
        if mode == "memory" && next_handshake < 2 {
            let label = ["touched", "released"][next_handshake];
            if captured
                .windows(label.len() + 6)
                .any(|w| w == format!("W31A:{label}\n").as_bytes())
            {
                in_flight.push(json!({"phase":label,"counters":counters(h)}));
                child
                    .0
                    .stdin
                    .as_mut()
                    .unwrap()
                    .write_all(b"continue\n")
                    .unwrap();
                next_handshake += 1;
            }
        }
        // SAFETY: only the retained handle of our child; zero-time observation.
        let wait = unsafe { WaitForSingleObject(h, 0) };
        if wait == WAIT_OBJECT_0 {
            break;
        }
        assert_eq!(wait, WAIT_TIMEOUT);
        assert!(
            Instant::now() < deadline,
            "fixture/handshake deadline; owned cleanup follows"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(mode != "memory" || next_handshake == 2);
    // These fixed children create no descendants; all their writes precede termination.
    drain_available(&mut stdout, &mut captured).unwrap();
    drain_available(&mut stderr_pipe, &mut stderr).unwrap();
    let observed_ns = start.elapsed().as_nanos().to_string();
    let after_exit = counters(h);
    let mut restricted = std::ptr::null_mut();
    // SAFETY: duplicate only our retained child handle into this process; no inheritance.
    assert_ne!(
        unsafe {
            DuplicateHandle(
                GetCurrentProcess(),
                h,
                GetCurrentProcess(),
                &mut restricted,
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                0,
                0,
            )
        },
        0
    );
    // SAFETY: successful DuplicateHandle transfers one owned handle, closed by OwnedHandle.
    let restricted = unsafe { OwnedHandle::from_raw_handle(restricted) };
    let limited_after_exit = counters(restricted.as_raw_handle() as HANDLE);
    let mut code = 0;
    // SAFETY: signaled retained process handle and writable u32.
    assert_ne!(unsafe { GetExitCodeProcess(h, &mut code) }, 0);
    assert_eq!(
        child.0.try_wait().unwrap().unwrap().code().unwrap() as u32,
        code
    );
    let captured = String::from_utf8(captured).unwrap();
    assert_eq!(code, if mode == "nonzero" { 7 } else { 0 });
    let report = json!({"fixture":mode,"creation_return_ns":created_ns,"termination_observed_ns":observed_ns,
        "limited_after_exit":limited_after_exit,"external_exit_code":code,"in_flight":in_flight,"after_exit":after_exit,
        "stdout":captured,"stderr":String::from_utf8(stderr).unwrap(),"cleanup":"termination_confirmed_owned_handle_released_on_drop"});
    println!("observation:{}", serde_json::to_string(&report).unwrap());
    report
}
#[test]
fn retained_handle_experiment() {
    assert_eq!(std::mem::size_of::<FILETIME>(), 8);
    assert_eq!(std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>(), 80);
    assert_eq!(
        std::mem::offset_of!(PROCESS_MEMORY_COUNTERS_EX, PeakWorkingSetSize),
        8
    );
    assert_eq!(
        std::mem::offset_of!(PROCESS_MEMORY_COUNTERS_EX, PrivateUsage),
        72
    );
    let mut reports = Vec::new();
    for _ in 0..5 {
        reports.push(observe("minimal"));
    }
    for _ in 0..3 {
        for mode in ["cpu_short", "cpu", "cpu_long", "memory_short"] {
            reports.push(observe(mode));
        }
    }
    for mode in ["memory", "nonzero"] {
        reports.push(observe(mode));
    }
    let evidence = json!({"schema":"nepteer.w31a-fixture-investigation.v1",
        "revision":option_env!("NEPTEER_HARNESS_REVISION").unwrap_or("unverified-local-build"),
        "target":"x86_64-pc-windows-msvc", "reports":reports,
        "invalid_handle":counters(std::ptr::null_mut()),
        "physical_target_executed":false,
        "method_acceptance":"requires_independent_review_of_raw_counters_not_test_exit_code"});
    std::fs::create_dir_all("target").unwrap();
    std::fs::write(
        "target/fixture-evidence.json",
        serde_json::to_vec_pretty(&evidence).unwrap(),
    )
    .unwrap();
    println!("{}", serde_json::to_string(&evidence).unwrap());
}

#[test]
fn zero_units_and_large_values_are_explicit() {
    assert_eq!(
        metric(0, "100ns")["state"],
        "returned_zero_semantics_require_review"
    );
    assert_eq!(metric(0, "100ns")["value"], "0");
    assert_eq!(metric(u64::MAX, "cycles")["value"], u64::MAX.to_string());
    assert_eq!(
        ticks(FILETIME {
            dwHighDateTime: 1,
            dwLowDateTime: 3
        }),
        4294967299
    );
    assert!(nepteer_system_snapshot_resource_harness::combined_cpu(u64::MAX, 1).is_none());
}

#[test]
fn stalled_handshake_has_owned_cleanup() {
    let mut child = OwnedChild(
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "fixture_child", "--ignored", "--nocapture"])
            .env("NEPTEER_W31A_FIXTURE", "stalled_handshake")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let h = child.0.as_raw_handle() as HANDLE;
    let mut output = Vec::new();
    let mut stdout = child.0.stdout.take().unwrap();
    let deadline = Instant::now() + Duration::from_millis(20);
    while Instant::now() < deadline {
        drain_available(&mut stdout, &mut output).unwrap();
        std::thread::sleep(Duration::from_millis(1));
    }
    // SAFETY: our child only; the finite stalled fixture should still be alive.
    assert_eq!(unsafe { WaitForSingleObject(h, 0) }, WAIT_TIMEOUT);
    child.0.kill().unwrap();
    assert_eq!(unsafe { WaitForSingleObject(h, 5000) }, WAIT_OBJECT_0);
    drain_available(&mut stdout, &mut output).unwrap();
    assert!(child.0.try_wait().unwrap().is_some());
}
