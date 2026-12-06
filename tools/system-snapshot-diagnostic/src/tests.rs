use super::*;
use std::{cell::Cell, rc::Rc};
use topology::{acquire, parse, Buffer, INSUFFICIENT_BUFFER, MAX_BYTES};

// Independently specified little-endian Windows x64 record, one core/group0/LP0:
// relationship=0 size=48; 24-byte processor prefix; one GROUP_AFFINITY.
const CORE0: [u8; 48] = [
    0, 0, 0, 0, 48, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1,
    0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
fn put16(b: &mut [u8], n: usize, v: u16) {
    b[n..n + 2].copy_from_slice(&v.to_le_bytes());
}
fn put32(b: &mut [u8], n: usize, v: u32) {
    b[n..n + 4].copy_from_slice(&v.to_le_bytes());
}
fn put64(b: &mut [u8], n: usize, v: u64) {
    b[n..n + 8].copy_from_slice(&v.to_le_bytes());
}
fn relation(kind: u32, masks: &[(u16, u64)]) -> Vec<u8> {
    let mut b = vec![0; 32 + 16 * masks.len()];
    let len = b.len() as u32;
    put32(&mut b, 0, kind);
    put32(&mut b, 4, len);
    put16(&mut b, 30, masks.len() as u16);
    for (i, (g, bits)) in masks.iter().enumerate() {
        put64(&mut b, 32 + 16 * i, *bits);
        put16(&mut b, 40 + 16 * i, *g);
    }
    b
}
fn groups(masks: &[u64]) -> Vec<u8> {
    let mut b = vec![0; 32 + 48 * masks.len()];
    let len = b.len() as u32;
    put32(&mut b, 0, 4);
    put32(&mut b, 4, len);
    put16(&mut b, 8, masks.len() as u16);
    put16(&mut b, 10, masks.len() as u16);
    for (i, bits) in masks.iter().enumerate() {
        b[32 + 48 * i] = 64;
        b[33 + 48 * i] = bits.count_ones() as u8;
        put64(&mut b, 72 + 48 * i, *bits);
    }
    b
}
fn fixture() -> Vec<u8> {
    [groups(&[1]), CORE0.to_vec(), relation(3, &[(0, 1)])].concat()
}
fn multi() -> Vec<u8> {
    [
        groups(&[3, 1u64 << 63]),
        relation(0, &[(0, 1)]),
        relation(0, &[(0, 2)]),
        relation(0, &[(1, 1u64 << 63)]),
        relation(3, &[(0, 3), (1, 1u64 << 63)]),
    ]
    .concat()
}
#[test]
fn n01_independent_core_bytes_single_group() {
    assert_eq!(relation(0, &[(0, 1)]), CORE0);
    let t = parse(&fixture()).unwrap().validate().unwrap();
    assert_eq!(
        (t.logical_processors, t.cores.len(), t.packages.len()),
        (1, 1, 1)
    );
}
#[test]
fn n02_multiple_groups_cores_packages_and_high_bit() {
    let t = parse(&multi()).unwrap().validate().unwrap();
    assert_eq!(t.groups, vec![0, 1]);
    assert_eq!(t.logical_processors, 3);
    assert_eq!(t.cores[2].processors[0].index, 63);
    let b = [
        groups(&[1, 1]),
        relation(0, &[(0, 1)]),
        relation(0, &[(1, 1)]),
        relation(3, &[(0, 1)]),
        relation(3, &[(1, 1)]),
    ]
    .concat();
    assert_eq!(parse(&b).unwrap().validate().unwrap().packages.len(), 2);
}
#[test]
fn n03_unknown_framing_skipped_without_coverage() {
    let mut b = vec![99, 0, 0, 0, 8, 0, 0, 0];
    b.extend(fixture());
    assert!(parse(&b).unwrap().validate().is_ok());
    assert!(parse(&b[..8]).unwrap().validate().is_err());
    b[4] = 0;
    assert!(parse(&b).is_err());
}
#[test]
fn n04_headers_sizes_and_containment() {
    for len in 0..8 {
        assert!(parse(&CORE0[..len]).is_err());
    }
    for size in [0, 4, 7, 9, 32, 40, 56, u32::MAX] {
        let mut b = CORE0;
        put32(&mut b, 4, size);
        assert!(parse(&b).is_err(), "size {size}");
    }
    let mut b = fixture();
    b.pop();
    assert!(parse(&b).is_err());
}
#[test]
fn n05_variable_arrays_and_invalid_counts() {
    for count in [0, 2, u16::MAX] {
        let mut b = CORE0;
        put16(&mut b, 30, count);
        assert!(parse(&b).is_err());
    }
    for (max, active) in [(0, 0), (1, 2), (1, u16::MAX)] {
        let mut b = groups(&[1]);
        put16(&mut b, 8, max);
        put16(&mut b, 10, active);
        assert!(parse(&b).is_err());
    }
    // SIZE_T overflow cannot be represented by u16 counts at 1 MiB; bounds still reject.
    let mut b = relation(3, &[(0, 1)]);
    put16(&mut b, 30, u16::MAX);
    assert!(parse(&b).is_err());
}
#[test]
fn n06_group_counts_and_mask_consistency() {
    for (max, active, mask) in [
        (0, 1, 1),
        (65, 1, 1),
        (64, 0, 0),
        (1, 2, 3),
        (64, 2, 1),
        (1, 1, 2),
    ] {
        let mut b = groups(&[mask]);
        b[32] = max;
        b[33] = active;
        assert!(parse(&b).is_err());
    }
    let b = [
        groups(&[1]),
        groups(&[1]),
        CORE0.to_vec(),
        relation(3, &[(0, 1)]),
    ]
    .concat();
    assert!(parse(&b).is_err());
}
#[test]
fn n07_semantic_coverage_duplicates_and_empty_masks() {
    for b in [
        [groups(&[1]), relation(3, &[(0, 1)])].concat(),
        [fixture(), CORE0.to_vec()].concat(),
        [groups(&[1]), relation(0, &[(1, 1)]), relation(3, &[(0, 1)])].concat(),
        [groups(&[1]), relation(0, &[(0, 0)]), relation(3, &[(0, 1)])].concat(),
        [groups(&[1]), CORE0.to_vec(), relation(3, &[(0, 1), (0, 1)])].concat(),
    ] {
        assert!(parse(&b).unwrap().validate().is_err());
    }
}
#[test]
fn n08_safe_unaligned_storage_and_record_alignment() {
    // Parser does not reinterpret pointers: even a borrowed unaligned byte slice is safe.
    let mut b = vec![0];
    b.extend(fixture());
    assert!(parse(&b[1..]).unwrap().validate().is_ok());
    let mut b = vec![99, 0, 0, 0, 9, 0, 0, 0, 0];
    b.extend(fixture());
    assert!(parse(&b).is_err());
}
fn fill(words: &mut [u64], bytes: &[u8]) {
    for (word, part) in words.iter_mut().zip(bytes.chunks(8)) {
        let mut b = [0; 8];
        b[..part.len()].copy_from_slice(part);
        *word = u64::from_le_bytes(b);
    }
}
#[test]
fn n09_negotiation_success_and_buffer_release() {
    let b = fixture();
    let mut calls = 0;
    let released = Rc::new(Cell::new(0));
    let t = acquire(
        |buffer, n| {
            calls += 1;
            if let Some(w) = buffer {
                assert_eq!(*n as usize, b.len());
                fill(w, &b);
                Ok(())
            } else {
                assert_eq!(*n, 0);
                *n = b.len() as u32;
                Err(122)
            }
        },
        |n| {
            let mut b = Buffer::allocate(n)?;
            b.released = Some(released.clone());
            Ok(b)
        },
    )
    .unwrap();
    assert!(t.validate().is_ok());
    assert_eq!(calls, 2);
    assert_eq!(released.get(), 1);
}
#[test]
fn n10_native_failures_do_not_reallocate_or_parse_undefined_data() {
    let mut calls = 0;
    let e = acquire(
        |_, n| {
            calls += 1;
            *n = u32::MAX;
            Err(5)
        },
        |_| panic!("unexpected allocation"),
    )
    .unwrap_err();
    assert_eq!(e.native_code, Some(5));
    assert_eq!(calls, 1);
    let released = Rc::new(Cell::new(0));
    let e = acquire(
        |b, n| {
            if b.is_none() {
                *n = 48;
                Err(122)
            } else {
                *n = u32::MAX;
                Err(87)
            }
        },
        |n| {
            let mut b = Buffer::allocate(n)?;
            b.released = Some(released.clone());
            Ok(b)
        },
    )
    .unwrap_err();
    assert_eq!(e.native_code, Some(87));
    assert_eq!(released.get(), 1);
}
#[test]
fn n11_invalid_initial_and_returned_lengths() {
    assert!(acquire(|_, _| Ok(()), |_| panic!()).is_err());
    assert!(acquire(|_, _| Err(122), |_| panic!()).is_err());
    for length in [0, 49] {
        assert!(acquire(
            |b, n| {
                if b.is_none() {
                    *n = 48;
                    Err(122)
                } else {
                    *n = length;
                    Ok(())
                }
            },
            Buffer::allocate
        )
        .is_err());
    }
    assert!(acquire(
        |b, n| {
            if b.is_none() {
                *n = 48;
            }
            Err(122)
        },
        Buffer::allocate
    )
    .is_err());
}
#[test]
fn n12_growth_retries_and_release_before_replacement() {
    let released = Rc::new(Cell::new(0));
    let mut allocations = 0;
    let e = acquire(
        |_, n| {
            *n += 48;
            Err(122)
        },
        |n| {
            assert_eq!(released.get(), allocations);
            allocations += 1;
            let mut b = Buffer::allocate(n)?;
            b.released = Some(released.clone());
            Ok(b)
        },
    )
    .unwrap_err();
    assert_eq!(e.kind, ErrorKind::RetryLimit);
    assert_eq!(allocations, 3);
    assert_eq!(released.get(), 3);
}
#[test]
fn n13_allocation_cap_and_failure() {
    assert_eq!(
        acquire(
            |_, n| {
                *n = MAX_BYTES as u32 + 1;
                Err(122)
            },
            |_| panic!()
        )
        .unwrap_err()
        .kind,
        ErrorKind::AllocationBound
    );
    assert_eq!(
        acquire(
            |_, n| {
                *n = 48;
                Err(122)
            },
            |_| Err(DiagnosticError::topology(ErrorKind::Allocation))
        )
        .unwrap_err()
        .kind,
        ErrorKind::Allocation
    );
    assert!(Buffer::allocate(0).is_err());
}
#[test]
fn n14_cleanup_after_parse_failure() {
    let released = Rc::new(Cell::new(0));
    let e = acquire(
        |b, n| {
            if b.is_none() {
                *n = 48;
                Err(122)
            } else {
                Ok(())
            }
        },
        |n| {
            let mut b = Buffer::allocate(n)?;
            b.released = Some(released.clone());
            Ok(b)
        },
    )
    .unwrap_err();
    assert_eq!(e.kind, ErrorKind::InvalidNativeOutput);
    assert_eq!(released.get(), 1);
}
#[test]
fn n15_growth_then_success() {
    let b = fixture();
    let mut calls = 0;
    let t = acquire(
        |buf, n| {
            calls += 1;
            match calls {
                1 => {
                    *n = 48;
                    Err(122)
                }
                2 => {
                    *n = b.len() as u32;
                    Err(122)
                }
                _ => {
                    fill(buf.unwrap(), &b);
                    Ok(())
                }
            }
        },
        Buffer::allocate,
    )
    .unwrap();
    assert!(t.validate().is_ok());
    assert_eq!(calls, 3);
}
struct ClockFixture(u64);
impl Clock for ClockFixture {
    fn now(&mut self) -> Result<Tick, DiagnosticError> {
        let n = self.0;
        self.0 += 1;
        Ok(Tick(Exact(n)))
    }
}
struct Fake {
    fail: [bool; 4],
    zero: bool,
    calls: Vec<Family>,
}
impl Fake {
    fn new(fail: [bool; 4]) -> Self {
        Self {
            fail,
            zero: false,
            calls: Vec::new(),
        }
    }
    fn check(&mut self, f: Family) -> Result<(), DiagnosticError> {
        self.calls.push(f);
        if self.fail[f.index()] {
            Err(DiagnosticError::native("fixture", 5))
        } else {
            Ok(())
        }
    }
}
impl Api for Fake {
    fn physical(&mut self) -> Result<PhysicalInput, DiagnosticError> {
        self.check(Family::Physical)?;
        Ok(PhysicalInput {
            total_bytes: Some(if self.zero { 0 } else { u64::MAX }),
            available_bytes: Some(0),
        })
    }
    fn commit(&mut self) -> Result<CommitInput, DiagnosticError> {
        self.check(Family::Commit)?;
        Ok(CommitInput {
            page_bytes: Some(1),
            charge_pages: Some(0),
            limit_pages: Some(u64::MAX),
        })
    }
    fn topology(&mut self) -> Result<TopologyInput, DiagnosticError> {
        self.check(Family::Topology)?;
        parse(&fixture())
    }
    fn uptime(&mut self) -> Result<u64, DiagnosticError> {
        self.check(Family::Uptime)?;
        Ok(0)
    }
}
fn report(fake: &mut Fake) -> Report {
    snapshot(fake, &mut ClockFixture(0)).unwrap()
}
#[test]
fn n16_complete_output_native_attribution_and_exact_values() {
    let mut fake = Fake::new([false; 4]);
    let r = report(&mut fake);
    assert_eq!(r.outcome, Outcome::Success);
    assert_eq!(r.exit_code, 0);
    assert_eq!(fake.calls.len(), 4);
    assert_eq!(r.request.source.backend, Backend::WindowsDiagnosticV1);
    let v = serde_json::to_value(&r).unwrap();
    assert_eq!(
        v["measurements"]["MEM01"]["view"]["observation"]["value"],
        u64::MAX.to_string()
    );
    assert_eq!(
        v["measurements"]["SYS01"]["view"]["observation"]["value"]["milliseconds"],
        "0"
    );
    assert_eq!(r.measurements.len(), 7);
    assert!(!serde_json::to_string(&r).unwrap().contains("last_valid"));
}
#[test]
fn n17_partial_and_complete_acquisition_failure() {
    let r = report(&mut Fake::new([true, false, true, false]));
    assert_eq!(r.outcome, Outcome::PartialSuccess);
    assert_eq!(r.exit_code, 2);
    assert!(r.families[0].observed_ms.is_none());
    assert_eq!(
        r.families[0].native_error.as_ref().unwrap().native_code,
        Some(5)
    );
    assert_eq!(
        r.measurements["MEM01"]["view"]["availability"],
        "Unavailable"
    );
    assert!(r.measurements["MEM01"]["view"]["observation"].is_null());
    let r = report(&mut Fake::new([true; 4]));
    assert_eq!(r.outcome, Outcome::AcquisitionFailure);
    assert_eq!(r.exit_code, 3);
    assert_eq!(r.families.len(), 4);
}
#[test]
fn n18_zero_and_semantic_failure_do_not_lose_other_fields() {
    let mut fake = Fake::new([false; 4]);
    fake.zero = true;
    let r = report(&mut fake);
    assert_eq!(r.outcome, Outcome::PartialSuccess);
    assert_eq!(r.measurements["MEM01"]["view"]["observation"]["value"], "0");
    assert_eq!(
        r.measurements["MEM04"]["view"]["latest"]["error"],
        "ZeroDenominator"
    );
    assert_eq!(r.measurements["MEM05"]["view"]["availability"], "Current");
}
#[test]
fn n19_independent_clock_context_and_cleanup() {
    let r = report(&mut Fake::new([false; 4]));
    assert_eq!(r.request.started, Tick(Exact(0)));
    for (i, f) in r.families.iter().enumerate() {
        assert_eq!(f.started_ms, Tick(Exact(1 + 3 * i as u64)));
        assert!(f.observed_ms.unwrap() >= f.started_ms);
        assert!(f.completed_ms >= f.observed_ms.unwrap());
    }
    assert_eq!(r.published_ms, Tick(Exact(13)));
    assert_eq!(r.completed_ms, Tick(Exact(14)));
    assert_eq!(r.measurements["MEM01"]["view"]["age_ms"], "11");
    assert_eq!(
        r.cleanup,
        "all_adapters_returned_buffers_released_owner_closed"
    );
}
#[test]
fn n20_clock_failure_and_reversal() {
    struct Bad;
    impl Clock for Bad {
        fn now(&mut self) -> Result<Tick, DiagnosticError> {
            Err(DiagnosticError::internal(ErrorKind::Time))
        }
    }
    let mut f = Fake::new([false; 4]);
    assert!(snapshot(&mut f, &mut Bad).is_err());
    assert!(f.calls.is_empty());
    struct Reverse(u64);
    impl Clock for Reverse {
        fn now(&mut self) -> Result<Tick, DiagnosticError> {
            let n = self.0;
            self.0 -= 1;
            Ok(Tick(Exact(n)))
        }
    }
    assert!(snapshot(&mut f, &mut Reverse(100)).is_err());
}
#[test]
fn n21_output_roundtrip_privacy_and_io_failure_after_cleanup() {
    let r = report(&mut Fake::new([false; 4]));
    let mut bytes = Vec::new();
    write_report(&r, &mut bytes).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v["schema"], "nepteer.system-snapshot-diagnostic.v1");
    assert_eq!(v["exit_code"], 0);
    let text = String::from_utf8(bytes).unwrap();
    for key in [
        "hostname",
        "username",
        "serial_number",
        "raw_buffer",
        "/Users/",
    ] {
        assert!(!text.contains(key));
    }
    struct Broken;
    impl std::io::Write for Broken {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    assert!(write_report(&r, &mut Broken).is_err());
    assert!(r.cleanup.contains("owner_closed"));
}
#[test]
fn n22_invocation_gate_and_exit_mapping() {
    for (arg, command) in [
        ("--help", Command::Help),
        ("--version", Command::Version),
        ("--snapshot", Command::Snapshot),
    ] {
        assert_eq!(parse_args(&[arg.into()]), Ok(command));
    }
    for args in [
        vec![],
        vec!["snapshot".into()],
        vec!["--snapshot".into(), "--repeat".into()],
        vec!["--help".into(), "--snapshot".into()],
    ] {
        assert_eq!(parse_args(&args), Err(Outcome::InvalidInvocation));
    }
    for (o, code) in [
        (Outcome::Success, 0),
        (Outcome::PartialSuccess, 2),
        (Outcome::AcquisitionFailure, 3),
        (Outcome::InvalidInvocation, 64),
        (Outcome::Unsupported, 65),
        (Outcome::InternalFailure, 70),
        (Outcome::OutputFailure, 74),
    ] {
        assert_eq!(o.exit_code(), code);
    }
}
#[test]
fn n23_w1_owner_diagnostic_demand_fences_and_finish() {
    let source = Source {
        backend: Backend::WindowsDiagnosticV1,
        identity: Exact(1),
        generation: Exact(1),
    };
    let mut o = Owner::diagnostic(source);
    let r = o.admit(Tick(Exact(0))).unwrap();
    assert_eq!(o.admit(Tick(Exact(0))), Err(Failure::Busy));
    assert_eq!(o.finish(r), Err(Failure::Busy));
    let completion = Completion {
        request: r,
        input: Input::Uptime(Sample {
            observed: Some(Tick(Exact(1))),
            completed: Tick(Exact(2)),
            result: Ok(Some(0)),
        }),
    };
    o.deliver(completion.clone()).unwrap();
    assert_eq!(o.deliver(completion.clone()), Err(Failure::Superseded));
    o.reset().unwrap();
    assert_eq!(o.deliver(completion), Err(Failure::Superseded));
    assert_eq!(o.lifecycle(), ownership::Lifecycle::PendingCleanup);
    o.finish(r).unwrap();
    o.shutdown();
    assert_eq!(o.lifecycle(), ownership::Lifecycle::Closed);
}
#[test]
fn n24_inherited_validator_boundaries_and_uptime_duration() {
    let p = PhysicalInput {
        total_bytes: Some(1),
        available_bytes: Some(2),
    }
    .validate();
    assert_eq!(p.available, Err(Failure::Bounds));
    assert!(p.total.is_ok());
    assert!(p.used.is_err());
    assert_eq!(
        CommitInput {
            page_bytes: Some(2),
            charge_pages: Some(u64::MAX),
            limit_pages: Some(1)
        }
        .validate(),
        Err(Failure::Overflow)
    );
    assert_eq!(
        Uptime::validate(Some(u64::MAX))
            .unwrap()
            .duration()
            .as_millis(),
        u128::from(u64::MAX)
    );
    assert_eq!(INSUFFICIENT_BUFFER, 122);
}
