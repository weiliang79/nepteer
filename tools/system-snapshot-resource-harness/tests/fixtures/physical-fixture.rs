// CI-only standalone fixture compiled explicitly with rustc, never a Cargo/distribution bin.
// No telemetry. Fixed --snapshot argument and finite controlled output/work modes only.
use std::{io::Write, time::Duration};
#[link(name = "kernel32")]
extern "system" {
    fn GetFileType(h: *mut std::ffi::c_void) -> u32;
    fn ReadFile(
        h: *mut std::ffi::c_void,
        b: *mut u8,
        n: u32,
        read: *mut u32,
        overlap: *mut std::ffi::c_void,
    ) -> i32;
    fn VirtualAlloc(p: *const std::ffi::c_void, n: usize, t: u32, protect: u32) -> *mut u8;
    fn VirtualFree(p: *mut u8, n: usize, t: u32) -> i32;
}
fn main() {
    assert_eq!(std::env::args().skip(1).collect::<Vec<_>>(), ["--snapshot"]);
    let h = std::env::var("NEPTEER_W31A2_SENTINEL")
        .unwrap()
        .parse::<usize>()
        .unwrap() as *mut std::ffi::c_void;
    let mut buf = [0u8; 36];
    let mut n = 0;
    let leaked = unsafe {
        GetFileType(h) == 1
            && ReadFile(h, buf.as_mut_ptr(), 36, &mut n, std::ptr::null_mut()) != 0
            && &buf[..n as usize] == b"NEPTEER-UNRELATED-INHERITABLE-SENTINEL"
    };
    assert!(!leaked, "unrelated inheritable sentinel leaked");
    eprintln!("sentinel_excluded");
    let mode = std::env::var("NEPTEER_W31A2_MODE").unwrap();
    let mut r = include_bytes!("physical-fixture-report.json").to_vec();
    match mode.as_str() {
        "valid" => {}
        "nonzero" => {
            std::io::stdout().write_all(&r).unwrap();
            std::process::exit(7)
        }
        "empty" => r.clear(),
        "malformed" => r = b"{".to_vec(),
        "encoding" => r = vec![255],
        "schema" => {
            r = String::from_utf8(r)
                .unwrap()
                .replace("nepteer.system-snapshot-diagnostic.v1", "other.schema")
                .into_bytes()
        }
        "revision" => {
            r = String::from_utf8(r)
                .unwrap()
                .replace("b41e1287a859bfdcb946138bba420d9232be05ca", "wrong")
                .into_bytes()
        }
        "target" => {
            r = String::from_utf8(r)
                .unwrap()
                .replace("x86_64-pc-windows-msvc", "wrong")
                .into_bytes()
        }
        "capability" => {
            r = String::from_utf8(r)
                .unwrap()
                .replace("MEM01", "OTHER")
                .into_bytes()
        }
        "exit_mismatch" => {
            r = String::from_utf8(r)
                .unwrap()
                .replace("\"exit_code\": 0", "\"exit_code\": 7")
                .into_bytes()
        }
        "partial" => {
            r = String::from_utf8(r)
                .unwrap()
                .replace(
                    "\"outcome\": \"Success\"",
                    "\"outcome\": \"PartialSuccess\"",
                )
                .into_bytes()
        }
        "both" => {
            // Finite fixture-only concurrent writers exercise both pipe backpressures.
            // The observer itself has no reader worker or extra thread.
            let writer = std::thread::spawn(|| {
                for _ in 0..4 {
                    std::io::stderr().write_all(&[b'e'; 8192]).unwrap();
                }
            });
            std::io::stdout().write_all(&r).unwrap();
            writer.join().unwrap();
            return;
        }
        "buffer" => r.extend_from_slice(&[b' '; 32768]),
        "exact_cap" => r.resize(8 * 1024 * 1024, b' '),
        "over_cap" => r.resize(8 * 1024 * 1024 + 1, b'x'),
        "stderr_over_cap" => {
            std::io::stderr().write_all(&vec![b'e'; 65537]).ok();
        }
        "memory" => unsafe {
            let p = VirtualAlloc(std::ptr::null(), 16 * 1024 * 1024, 0x3000, 4);
            assert!(!p.is_null());
            for i in (0..16 * 1024 * 1024).step_by(4096) {
                p.add(i).write_volatile(1);
            }
            assert_ne!(VirtualFree(p, 0, 0x8000), 0);
        },
        "stalled" => std::thread::sleep(Duration::from_secs(3)),
        _ => panic!("invalid controlled mode"),
    }
    std::io::stdout().write_all(&r).ok();
}
