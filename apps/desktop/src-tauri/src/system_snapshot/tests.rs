use super::{measurements::*, ownership::*, state::*, topology::*, *};

fn tick(n: u64) -> Tick {
    Tick(Exact(n))
}
fn source() -> Source {
    Source {
        backend: Backend::SyntheticV1,
        identity: Exact(1),
        generation: Exact(0),
    }
}
fn request(n: u64) -> Request {
    Request {
        source: source(),
        sequence: Exact(n),
        started: tick(n * 10),
    }
}
fn sample<T>(value: T, observed: u64, completed: u64) -> Sample<T> {
    Sample {
        observed: Some(tick(observed)),
        completed: tick(completed),
        result: Ok(value),
    }
}
fn physical(t: Option<u64>, a: Option<u64>) -> PhysicalInput {
    PhysicalInput {
        total_bytes: t,
        available_bytes: a,
    }
}
fn memory(t: u64, a: u64) -> Physical {
    physical(Some(t), Some(a)).validate()
}
fn commit(page: Option<u64>, charge: Option<u64>, limit: Option<u64>) -> Result<Commit, Failure> {
    CommitInput {
        page_bytes: page,
        charge_pages: charge,
        limit_pages: limit,
    }
    .validate()
}
fn topology(groups: u16) -> TopologyInput {
    let mut records = Vec::new();
    for group in 0..groups {
        records.push(Record {
            length: 2,
            relationship: Relationship::Group(Mask { group, bits: 15 }),
        });
        for core in 0..2 {
            records.push(Record {
                length: 2,
                relationship: Relationship::Core {
                    id: u32::from(group) * 2 + core,
                    masks: vec![Mask {
                        group,
                        bits: 3 << (core * 2),
                    }],
                },
            });
        }
        records.push(Record {
            length: 2,
            relationship: Relationship::Package {
                id: u32::from(group),
                masks: vec![Mask { group, bits: 15 }],
            },
        });
    }
    TopologyInput {
        extent: records.len() * 2,
        records,
    }
}
fn completion(request: Request, input: Input) -> Completion {
    Completion { request, input }
}
fn deliver_memory(s: &mut State, r: Request, total: Option<u64>, available: Option<u64>) {
    s.apply(completion(
        r,
        Input::Physical(sample(
            physical(total, available),
            r.started.0 .0 + 1,
            r.started.0 .0 + 2,
        )),
    ))
    .unwrap();
}
fn all_inputs(r: Request) -> Vec<Completion> {
    let base = r.started.0 .0;
    vec![
        completion(
            r,
            Input::Physical(sample(physical(Some(100), Some(40)), base + 1, base + 2)),
        ),
        completion(
            r,
            Input::Commit(sample(
                CommitInput {
                    page_bytes: Some(4096),
                    charge_pages: Some(2),
                    limit_pages: Some(4),
                },
                base + 3,
                base + 4,
            )),
        ),
        completion(r, Input::Topology(sample(topology(1), base + 5, base + 6))),
        completion(r, Input::Uptime(sample(Some(0), base + 7, base + 8))),
    ]
}
fn failed(family: Family, r: Request, reason: Failure) -> Completion {
    fn error<T>(r: Request, reason: Failure) -> Sample<T> {
        Sample {
            observed: None,
            completed: tick(r.started.0 .0 + 2),
            result: Err(reason),
        }
    }
    completion(
        r,
        match family {
            Family::Physical => Input::Physical(error(r, reason)),
            Family::Commit => Input::Commit(error(r, reason)),
            Family::Topology => Input::Topology(error(r, reason)),
            Family::Uptime => Input::Uptime(error(r, reason)),
        },
    )
}
const FAMILIES: [Family; 4] = [
    Family::Physical,
    Family::Commit,
    Family::Topology,
    Family::Uptime,
];

#[test]
fn w01_exact_scope_and_zero_serialization() {
    assert_eq!(CAPABILITIES.len(), 7);
    assert_eq!(
        serde_json::to_value(CAPABILITIES).unwrap(),
        serde_json::json!(["MEM01", "MEM02", "MEM03", "MEM04", "MEM05", "CPU03", "SYS01"])
    );
    assert_eq!(serde_json::to_string(&Bytes(Exact(0))).unwrap(), "\"0\"");
    assert_eq!(
        serde_json::to_string(&Bytes(Exact(u64::MAX))).unwrap(),
        "\"18446744073709551615\""
    );
}
#[test]
fn w02_physical_normal_and_rounding() {
    let p = memory(300, 100);
    assert_eq!(p.total, Ok(Bytes(Exact(300))));
    assert_eq!(p.available, Ok(Bytes(Exact(100))));
    assert_eq!(p.used, Ok(Bytes(Exact(200))));
    assert_eq!(p.utilization.unwrap().hundredths_percent, 6666);
}
#[test]
fn w03_physical_zero_semantics() {
    assert_eq!(memory(100, 100).used, Ok(Bytes(Exact(0))));
    assert_eq!(memory(100, 100).utilization.unwrap().hundredths_percent, 0);
    assert_eq!(
        memory(100, 0).utilization.unwrap().hundredths_percent,
        10_000
    );
    let zero = memory(0, 0);
    assert_eq!(zero.total, Ok(Bytes(Exact(0))));
    assert_eq!(zero.used, Ok(Bytes(Exact(0))));
    assert_eq!(zero.utilization, Err(Failure::ZeroDenominator));
}
#[test]
fn w04_physical_invalid_and_missing_are_field_specific() {
    let p = memory(10, 11);
    assert!(p.total.is_ok());
    assert_eq!(p.available, Err(Failure::Bounds));
    assert!(p.used.is_err());
    assert!(p.utilization.is_err());
    let p = physical(None, Some(0)).validate();
    assert!(p.total.is_err());
    assert_eq!(p.available, Ok(Bytes(Exact(0))));
    assert!(p.used.is_err());
    let p = physical(Some(100), None).validate();
    assert!(p.total.is_ok());
    assert!(p.available.is_err());
    assert!(p.used.is_err());
}
#[test]
fn w05_physical_integer_boundaries() {
    assert_eq!(memory(u64::MAX, 0).used, Ok(Bytes(Exact(u64::MAX))));
    assert_eq!(
        memory(u64::MAX, 0).utilization.unwrap().hundredths_percent,
        10_000
    );
    assert_eq!(memory(u64::MAX, u64::MAX - 1).used, Ok(Bytes(Exact(1))));
}
#[test]
fn w06_commit_pages_and_no_invented_limit_bound() {
    let c = commit(Some(4096), Some(2), Some(3)).unwrap();
    assert_eq!(c.charge, Bytes(Exact(8192)));
    assert_eq!(c.limit, Bytes(Exact(12288)));
    assert_eq!(
        commit(Some(1), Some(u64::MAX), Some(0)).unwrap().charge,
        Bytes(Exact(u64::MAX))
    );
    assert_eq!(
        commit(Some(4096), Some(0), Some(0)).unwrap().charge,
        Bytes(Exact(0))
    );
}
#[test]
fn w07_commit_invalid_overflow_and_missing() {
    assert_eq!(commit(Some(0), Some(1), Some(1)), Err(Failure::Bounds));
    assert_eq!(commit(None, Some(1), Some(1)), Err(Failure::Missing));
    assert_eq!(
        commit(Some(2), Some(u64::MAX), Some(1)),
        Err(Failure::Overflow)
    );
    assert_eq!(
        commit(Some(2), Some(1), Some(u64::MAX)),
        Err(Failure::Overflow)
    );
    assert_eq!(commit(Some(1), None, Some(1)), Err(Failure::Missing));
    assert_eq!(commit(Some(1), Some(1), None), Err(Failure::Missing));
}
#[test]
fn w08_topology_single_and_multiple_groups() {
    let t = topology(1).validate().unwrap();
    assert_eq!(t.logical_processors, 4);
    assert_eq!(t.cores.len(), 2);
    assert_eq!(t.packages.len(), 1);
    let t = topology(2).validate().unwrap();
    assert_eq!(t.logical_processors, 8);
    assert_eq!(t.groups, vec![0, 1]);
    assert_eq!(t.cores.len(), 4);
    assert_eq!(t.packages.len(), 2);
    assert_ne!(t.cores[0].processors[0], t.cores[2].processors[0]);
}
#[test]
fn w09_topology_masks_duplicates_and_coverage() {
    let mut t = topology(1);
    t.records[0].relationship = Relationship::Group(Mask { group: 0, bits: 0 });
    assert_eq!(t.validate(), Err(Failure::Bounds));
    let mut t = topology(1);
    t.records.push(t.records[0].clone());
    t.extent += 2;
    assert_eq!(t.validate(), Err(Failure::Duplicate));
    let mut t = topology(1);
    t.records[2] = t.records[1].clone();
    assert_eq!(t.validate(), Err(Failure::Duplicate));
    let mut t = topology(1);
    t.records[1].relationship = Relationship::Core {
        id: 0,
        masks: vec![Mask { group: 1, bits: 3 }],
    };
    assert_eq!(t.validate(), Err(Failure::Coverage));
    let mut t = topology(1);
    t.records[1].relationship = Relationship::Core {
        id: 0,
        masks: vec![],
    };
    t.records[1].length = 2;
    assert_eq!(t.validate(), Err(Failure::Coverage));
}
#[test]
fn w10_topology_framing_unknown_and_offset_overflow() {
    let mut t = topology(1);
    t.records[0].length = 0;
    assert_eq!(t.validate(), Err(Failure::Record));
    let mut t = topology(1);
    t.extent -= 1;
    assert_eq!(t.validate(), Err(Failure::Record));
    let mut t = topology(1);
    t.extent += 1;
    assert_eq!(t.validate(), Err(Failure::Coverage));
    let mut t = topology(1);
    t.records.push(Record {
        length: 1,
        relationship: Relationship::Unknown(999),
    });
    t.extent += 1;
    assert!(t.validate().is_ok());
    let t = TopologyInput {
        extent: usize::MAX,
        records: vec![
            Record {
                length: usize::MAX,
                relationship: Relationship::Unknown(1),
            },
            Record {
                length: 1,
                relationship: Relationship::Unknown(2),
            },
        ],
    };
    assert_eq!(t.validate(), Err(Failure::Overflow));
    assert!(topology(0).validate().is_err());
}
#[test]
fn w11_topology_package_and_core_partitions() {
    let mut t = topology(1);
    t.records[2].relationship = Relationship::Core {
        id: 1,
        masks: vec![Mask { group: 0, bits: 3 }],
    };
    assert_eq!(t.validate(), Err(Failure::Duplicate));
    let mut t = topology(1);
    t.records[3].relationship = Relationship::Package {
        id: 0,
        masks: vec![Mask { group: 0, bits: 7 }],
    };
    assert_eq!(t.validate(), Err(Failure::Coverage));
    let mut t = topology(1);
    t.records[3].relationship = Relationship::Package {
        id: 0,
        masks: vec![Mask { group: 0, bits: 5 }],
    };
    t.records.push(Record {
        length: 2,
        relationship: Relationship::Package {
            id: 1,
            masks: vec![Mask { group: 0, bits: 10 }],
        },
    });
    t.extent += 2;
    assert_eq!(t.validate(), Err(Failure::Coverage)); // cores split across packages
}
#[test]
fn w12_uptime_zero_large_and_duration() {
    assert_eq!(
        Uptime::validate(Some(0)).unwrap().duration(),
        std::time::Duration::ZERO
    );
    assert_eq!(
        Uptime::validate(Some(u64::MAX))
            .unwrap()
            .duration()
            .as_millis(),
        u128::from(u64::MAX)
    );
    assert_eq!(Uptime::validate(None), Err(Failure::Missing));
}
#[test]
fn w13_independent_observation_times_and_shared_request() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    for c in all_inputs(r).into_iter().rev() {
        s.apply(c).unwrap();
    }
    assert!(s.all_received());
    assert_eq!(s.total.last_valid.as_ref().unwrap().observed, tick(11));
    assert_eq!(s.commit.last_valid.as_ref().unwrap().observed, tick(13));
    assert_eq!(s.topology.last_valid.as_ref().unwrap().observed, tick(15));
    assert_eq!(s.uptime.last_valid.as_ref().unwrap().observed, tick(17));
    assert_eq!(s.total.last_valid.as_ref().unwrap().request, r);
    let json = serde_json::to_value(&s).unwrap();
    assert_eq!(json["commit"]["last_valid"]["value"]["charge"], "8192");
    assert_eq!(
        json["topology"]["last_valid"]["value"]["logical_processors"],
        4
    );
    assert_eq!(json["uptime"]["last_valid"]["value"]["milliseconds"], "0");
}
#[test]
fn w14_partial_failure_and_same_observation_derivation() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    deliver_memory(&mut s, r, Some(100), Some(25));
    s.apply(failed(Family::Commit, r, Failure::Acquisition))
        .unwrap();
    s.apply(completion(r, Input::Topology(sample(topology(1), 15, 16))))
        .unwrap();
    assert!(s.used.last_valid.is_some());
    assert!(s.commit.last_valid.is_none());
    assert!(s.topology.last_valid.is_some());
    let r = request(2);
    s.begin(r).unwrap();
    deliver_memory(&mut s, r, None, Some(10));
    assert_eq!(
        s.available.last_valid.as_ref().unwrap().value,
        Bytes(Exact(10))
    );
    let used = s.used.view(tick(30), None).unwrap();
    assert_eq!(used.availability, Availability::Retained);
    assert_eq!(used.observation.unwrap().value, Bytes(Exact(75)));
    assert_eq!(used.observation.unwrap().observed, tick(11));
}
#[test]
fn w15_complete_failure_repeated_failure_and_recovery() {
    let mut s = State::new(source());
    assert_eq!(
        s.total.view(tick(0), None).unwrap().availability,
        Availability::NotObserved
    );
    for n in 1..=2 {
        let r = request(n);
        s.begin(r).unwrap();
        for f in FAMILIES {
            s.apply(failed(f, r, Failure::Acquisition)).unwrap();
        }
        assert!(s.all_received());
    }
    assert_eq!(
        s.total.view(tick(30), None).unwrap().availability,
        Availability::Unavailable
    );
    assert!(s.topology.last_valid.is_none());
    let r = request(3);
    s.begin(r).unwrap();
    deliver_memory(&mut s, r, Some(10), Some(0));
    assert_eq!(
        s.total.view(tick(40), None).unwrap().availability,
        Availability::Current
    );
}
#[test]
fn w16_freshness_retention_and_reads_do_not_renew_age() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    deliver_memory(&mut s, r, Some(100), Some(50));
    assert_eq!(
        s.total.view(tick(16), Some(5)).unwrap().availability,
        Availability::Current
    );
    assert_eq!(
        s.total.view(tick(17), Some(5)).unwrap().availability,
        Availability::Stale
    );
    assert_eq!(s.total.view(tick(19), None).unwrap().age_ms, Some(Exact(8)));
    let r = request(2);
    s.begin(r).unwrap();
    s.apply(failed(Family::Physical, r, Failure::Temporary))
        .unwrap();
    let view = s.total.view(tick(30), None).unwrap();
    assert_eq!(view.availability, Availability::Retained);
    assert_eq!(view.age_ms, Some(Exact(19)));
}
#[test]
fn w17_late_success_failure_duplicate_and_old_generation() {
    let mut s = State::new(source());
    let old = request(1);
    s.begin(old).unwrap();
    let new = request(2);
    s.begin(new).unwrap();
    deliver_memory(&mut s, new, Some(20), Some(0));
    for c in [
        completion(
            old,
            Input::Physical(sample(physical(Some(999), Some(0)), 11, 40)),
        ),
        failed(Family::Physical, old, Failure::Acquisition),
    ] {
        assert_eq!(s.apply(c), Err(Failure::Superseded));
    }
    assert_eq!(
        s.apply(failed(Family::Physical, new, Failure::Acquisition)),
        Err(Failure::Superseded)
    );
    s.reset().unwrap();
    assert!(s.total.last_valid.is_none());
    assert_eq!(
        s.apply(failed(Family::Commit, new, Failure::Acquisition)),
        Err(Failure::Superseded)
    );
    assert_eq!(s.begin(new), Err(Failure::Superseded));
}
#[test]
fn w18_invalid_time_is_rejected_without_consuming_family() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    for (observed, completed) in [
        (Some(tick(9)), tick(12)),
        (Some(tick(13)), tick(12)),
        (None, tick(12)),
        (Some(tick(9)), tick(9)),
    ] {
        assert_eq!(
            s.apply(completion(
                r,
                Input::Uptime(Sample {
                    observed,
                    completed,
                    result: Ok(Some(0))
                })
            )),
            Err(Failure::Time)
        );
    }
    s.apply(completion(r, Input::Uptime(sample(Some(0), 11, 12))))
        .unwrap();
    assert!(s.uptime.view(tick(11), None).is_err());
    assert_eq!(tick(5).age(tick(4)), Err(Failure::Time));
}
#[test]
fn w19_uptime_discontinuity_and_generation_reset() {
    let mut s = State::new(source());
    for (n, value) in [(1, 100), (2, 50)] {
        let r = request(n);
        s.begin(r).unwrap();
        s.apply(completion(
            r,
            Input::Uptime(sample(Some(value), n * 10 + 1, n * 10 + 2)),
        ))
        .unwrap();
    }
    assert_eq!(
        s.uptime.latest.as_ref().unwrap().error,
        Some(Failure::Discontinuity)
    );
    assert_eq!(
        s.uptime.last_valid.as_ref().unwrap().value.milliseconds,
        Exact(100)
    );
    s.reset().unwrap();
    let r = Request {
        source: s.source(),
        ..request(3)
    };
    s.begin(r).unwrap();
    s.apply(completion(r, Input::Uptime(sample(Some(0), 31, 32))))
        .unwrap();
    assert_eq!(s.uptime.last_valid.unwrap().value.milliseconds, Exact(0));
}
#[test]
fn w20_serialization_partial_failed_unsupported_and_zero() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    deliver_memory(&mut s, r, Some(0), Some(0));
    s.apply(failed(Family::Commit, r, Failure::Acquisition))
        .unwrap();
    let v = serde_json::to_value(&s).unwrap();
    assert_eq!(v["total"]["last_valid"]["value"], "0");
    assert_eq!(v["commit"]["last_valid"], serde_json::Value::Null);
    assert_eq!(v["utilization"]["latest"]["error"], "ZeroDenominator");
    assert_eq!(v["domain"], "SystemSnapshot");
    assert_eq!(v["source"]["backend"], "SyntheticV1");
    let r = request(2);
    s.begin(r).unwrap();
    s.apply(failed(Family::Physical, r, Failure::Unsupported))
        .unwrap();
    let view = s.total.view(tick(30), None).unwrap();
    assert_eq!(view.availability, Availability::Unavailable);
    assert!(view.observation.is_none());
    assert!(s.total.last_valid.is_some());
    assert_eq!(
        serde_json::to_value(view).unwrap()["observation"],
        serde_json::Value::Null
    );
}
#[test]
fn w21_single_owner_two_consumers_and_bounded_overlapping_demand() {
    let mut o = Owner::new(source());
    assert_eq!(o.admit(tick(10)), Err(Failure::NoDemand));
    o.interest(Consumer::Dashboard, true).unwrap();
    o.interest(Consumer::Qam, true).unwrap();
    let r = o.admit(tick(10)).unwrap();
    for _ in 0..100 {
        o.interest(Consumer::Qam, true).unwrap();
        assert_eq!(o.admit(tick(10)), Err(Failure::Busy));
    }
    for c in all_inputs(r) {
        o.deliver(c).unwrap();
    }
    assert!(std::ptr::eq(
        o.publication(Consumer::Dashboard).unwrap(),
        o.publication(Consumer::Qam).unwrap()
    ));
    assert_eq!(o.lifecycle(), Lifecycle::InFlight);
    o.finish(r).unwrap();
    assert_eq!(o.lifecycle(), Lifecycle::Idle);
}
#[test]
fn w22_one_consumer_departure_does_not_cancel_other() {
    let mut o = Owner::new(source());
    o.interest(Consumer::Dashboard, true).unwrap();
    o.interest(Consumer::Qam, true).unwrap();
    let r = o.admit(tick(10)).unwrap();
    o.interest(Consumer::Dashboard, false).unwrap();
    assert_eq!(o.lifecycle(), Lifecycle::InFlight);
    assert!(o.publication(Consumer::Dashboard).is_none());
    for c in all_inputs(r) {
        o.deliver(c).unwrap();
    }
    assert!(o
        .publication(Consumer::Qam)
        .unwrap()
        .total
        .last_valid
        .is_some());
    o.finish(r).unwrap();
}
#[test]
fn w23_final_departure_return_and_actual_cleanup() {
    let mut o = Owner::new(source());
    o.interest(Consumer::Qam, true).unwrap();
    let r = o.admit(tick(10)).unwrap();
    o.interest(Consumer::Qam, false).unwrap();
    assert_eq!(o.lifecycle(), Lifecycle::PendingCleanup);
    o.interest(Consumer::Dashboard, true).unwrap();
    assert_eq!(o.admit(tick(20)), Err(Failure::Busy));
    assert!(o.publication(Consumer::Dashboard).is_none());
    assert_eq!(o.deliver(all_inputs(r).remove(0)), Err(Failure::Superseded));
    o.finish(r).unwrap();
    let next = o.admit(tick(20)).unwrap();
    assert!(next.sequence > r.sequence);
    assert_eq!(o.finish(r), Err(Failure::Superseded));
    assert_eq!(o.lifecycle(), Lifecycle::InFlight);
    for c in all_inputs(next) {
        o.deliver(c).unwrap();
    }
    o.finish(next).unwrap();
    assert_eq!(o.lifecycle(), Lifecycle::Idle);
    assert_eq!(
        o.deliver(failed(Family::Physical, r, Failure::Acquisition)),
        Err(Failure::Superseded)
    );
    assert_eq!(o.state().total.last_valid.as_ref().unwrap().request, next);
}
#[test]
fn w24_shutdown_late_results_and_no_premature_release() {
    let mut o = Owner::new(source());
    o.interest(Consumer::Dashboard, true).unwrap();
    let r = o.admit(tick(10)).unwrap();
    assert_eq!(o.finish(r), Err(Failure::Busy));
    o.shutdown();
    assert_eq!(o.lifecycle(), Lifecycle::PendingCleanup);
    assert_eq!(o.admit(tick(20)), Err(Failure::Closed));
    assert!(o.publication(Consumer::Dashboard).is_none());
    assert_eq!(o.deliver(all_inputs(r).remove(0)), Err(Failure::Superseded));
    o.finish(r).unwrap();
    assert_eq!(o.lifecycle(), Lifecycle::Closed);
    assert_eq!(o.interest(Consumer::Qam, true), Err(Failure::Closed));
    o.shutdown();
    assert_eq!(o.lifecycle(), Lifecycle::Closed);
}
#[test]
fn w25_reset_keeps_old_owner_until_completion_and_isolates_other_owner() {
    let mut a = Owner::new(source());
    let mut b = Owner::new(Source {
        identity: Exact(2),
        ..source()
    });
    a.interest(Consumer::Dashboard, true).unwrap();
    b.interest(Consumer::Qam, true).unwrap();
    let old = a.admit(tick(10)).unwrap();
    let other = b.admit(tick(10)).unwrap();
    a.reset().unwrap();
    assert_eq!(a.lifecycle(), Lifecycle::PendingCleanup);
    assert_eq!(a.admit(tick(20)), Err(Failure::Busy));
    assert_eq!(
        a.deliver(failed(Family::Physical, old, Failure::Acquisition)),
        Err(Failure::Superseded)
    );
    a.finish(old).unwrap();
    let new = a.admit(tick(20)).unwrap();
    assert_ne!(old.source.generation, new.source.generation);
    assert_eq!(b.lifecycle(), Lifecycle::InFlight);
    assert_eq!(a.finish(other), Err(Failure::Superseded));
    for c in all_inputs(other) {
        b.deliver(c).unwrap();
    }
    b.finish(other).unwrap();
    assert!(b.state().topology.last_valid.is_some());
}
#[test]
fn w26_generation_overflow_and_sequence_and_clock_fences() {
    let mut s = State::new(Source {
        generation: Exact(u64::MAX),
        ..source()
    });
    assert_eq!(s.reset(), Err(Failure::Overflow));
    assert_eq!(s.source().generation, Exact(u64::MAX));
    let mut s = State::new(source());
    s.begin(request(2)).unwrap();
    assert_eq!(s.begin(request(1)), Err(Failure::Superseded));
    assert_eq!(
        s.begin(Request {
            started: tick(0),
            ..request(3)
        }),
        Err(Failure::Time)
    );
}
#[test]
fn w27_synthetic_failures_do_not_replace_independent_valid_families() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    for c in all_inputs(r) {
        s.apply(c).unwrap();
    }
    let r = request(2);
    s.begin(r).unwrap();
    for f in FAMILIES {
        s.apply(failed(f, r, Failure::Acquisition)).unwrap();
    }
    assert_eq!(
        s.commit.view(tick(30), None).unwrap().availability,
        Availability::Retained
    );
    assert_eq!(
        s.topology.view(tick(30), None).unwrap().availability,
        Availability::Retained
    );
    let r = request(3);
    s.begin(r).unwrap();
    s.apply(completion(
        r,
        Input::Commit(sample(
            CommitInput {
                page_bytes: Some(0),
                charge_pages: Some(1),
                limit_pages: Some(1),
            },
            31,
            32,
        )),
    ))
    .unwrap();
    deliver_memory(&mut s, r, Some(10), Some(5));
    assert_eq!(
        s.total.view(tick(40), None).unwrap().availability,
        Availability::Current
    );
    assert_eq!(
        s.commit.latest.as_ref().unwrap().error,
        Some(Failure::Bounds)
    );
    assert_eq!(s.topology.last_valid.as_ref().unwrap().observed, tick(15));
}

#[test]
fn w28_completion_high_water_prevents_observation_regression() {
    let mut s = State::new(source());
    let r = request(1);
    s.begin(r).unwrap();
    s.apply(completion(r, Input::Uptime(sample(Some(100), 90, 100))))
        .unwrap();
    assert_eq!(s.begin(request(2)), Err(Failure::Time));
    let next = Request {
        started: tick(100),
        ..request(2)
    };
    s.begin(next).unwrap();
    s.apply(completion(next, Input::Uptime(sample(Some(101), 100, 101))))
        .unwrap();
    assert_eq!(s.uptime.last_valid.unwrap().observed, tick(100));
}
#[test]
fn w29_topology_group_mask_identity_and_high_bit() {
    let mut t = topology(1);
    t.records[1].relationship = Relationship::Core {
        id: 0,
        masks: vec![Mask { group: 0, bits: 1 }, Mask { group: 0, bits: 2 }],
    };
    t.records[1].length = 3;
    t.extent += 1;
    assert_eq!(t.validate(), Err(Failure::Duplicate));
    let t = TopologyInput {
        extent: 6,
        records: vec![
            Record {
                length: 2,
                relationship: Relationship::Group(Mask {
                    group: 7,
                    bits: 1u64 << 63,
                }),
            },
            Record {
                length: 2,
                relationship: Relationship::Core {
                    id: 0,
                    masks: vec![Mask {
                        group: 7,
                        bits: 1u64 << 63,
                    }],
                },
            },
            Record {
                length: 2,
                relationship: Relationship::Package {
                    id: 0,
                    masks: vec![Mask {
                        group: 7,
                        bits: 1u64 << 63,
                    }],
                },
            },
        ],
    }
    .validate()
    .unwrap();
    assert_eq!(
        t.cores[0].processors,
        vec![Processor {
            group: 7,
            index: 63
        }]
    );
}
