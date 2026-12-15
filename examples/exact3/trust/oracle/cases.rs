// Public-interface cases beyond the crate's own tests: states and roots a
// caller can build by hand, each bound of the timestamp epoch at and past it,
// and pairs of faults whose order of refusal Rust fixes. Compiled into the
// harvest, where each call records a vector for the K replay, and into the
// probe test, where the unmodified crate and the adapter print the same rows.
fn public_cases(v: &dyn Ed25519Verifier) -> Vec<String> {
    let (a, b, t, u, z, y) = (kp(11), kp(12), kp(13), kp(14), kp(15), kp(16));
    let p = VerifierPolicy::default();
    let now = Some(101);
    let mut rows: Vec<String> = Vec::new();
    macro_rules! row {
        ($name:expr, $value:expr) => {
            rows.push(format!("{} {:?}", $name, $value))
        };
    }
    let automated = FreshnessPolicy::Automated { max_age_secs: 300 };
    let signed_head = FreshnessPolicy::SignedHead { max_age_secs: 300 };
    let tg = make_targets(1, 100, 300, "a", &[&t]);
    let stamp = make_timestamp(3, 100, 300, 1, &tg, &[&z]);
    let (zid, yid) = (pub_entry(&z).key_id, pub_entry(&y).key_id);
    let foreign = |n: usize| -> Vec<String> { (0..n).map(|i| format!("{i:064x}")).collect() };
    let with = |n: usize, id: &String| -> Vec<String> { [foreign(n), vec![id.clone()]].concat() };

    // The timestamp epoch. The floor is 4 and the timestamp offered is 3, so
    // the release is accepted exactly when no epoch id names a timestamp key
    // of the root. One root has one timestamp key and one has two, so an
    // epoch may hold only the first or only the second.
    let mut lists: Vec<(String, Vec<String>)> = Vec::new();
    for n in [0, 1, 31, 32, 33, 34, 128] {
        lists.push((format!("foreign-{n}"), foreign(n)));
    }
    lists.push(("malformed".into(), vec!["not-a-key-id".into()]));
    lists.push(("uppercase".into(), vec![zid.to_uppercase()]));
    lists.push(("late".into(), [vec!["foreign".to_string(); 33], vec![zid.clone()]].concat()));
    lists.push((
        "mixed".into(),
        vec!["\u{1f980}".repeat(500), zid.clone(), String::new(), zid.clone()],
    ));
    lists.push(("holds-z".into(), vec![zid.clone()]));
    lists.push(("holds-y".into(), vec![yid.clone()]));
    lists.push(("unsorted".into(), vec![format!("{:064x}", 9), zid.clone(), format!("{:064x}", 3)]));
    for n in [29, 30, 31, 32] {
        lists.push((format!("z-and-{n}"), with(n, &zid)));
    }
    for (keys, ts) in [("one", vec![&z]), ("two", vec![&z, &y])] {
        let root = make_root(1, 100, 2000, automated, &[&a, &b], &[&t, &u], &ts, &[&a, &b]);
        let plain = verify_root_chain(&initial_state(root, 100), now, &[], v, p).unwrap();
        for (name, ids) in &lists {
            let mut s = plain.next_state.clone();
            s.timestamp_seq_floor = 4;
            s.timestamp_floor_keys = Some(ids.clone());
            row!(
                format!("update-{keys}-{name}"),
                verify_update(&s, now, &[], Some(&stamp), &tg, v, p)
            );
            let mut next = plain.root.clone();
            next.version = 2;
            next.timestamp = role_keys(1, &[&z, &u]);
            let step = sign_payload(&serialize_root(&next), &[&a, &b]);
            row!(
                format!("rotation-{keys}-{name}"),
                verify_root_chain(&s, now, &[&step], v, p)
            );
            let mut r = plain.clone();
            r.next_state = s;
            r.next_state.timestamp_seq_floor = 3;
            row!(
                format!("release-{keys}-{name}"),
                verify_release(&r, now, Some(&stamp), &tg, v, p)
            );
        }
    }

    // A VerifiedRoot edited after the chain returned it. Rust reads the
    // metadata it is given and never the root bytes beside it.
    let head = make_root(1, 100, 2000, signed_head, &[&a, &b], &[&t, &u], &[&z], &[&a, &b]);
    let built = verify_root_chain(&initial_state(head.clone(), 100), now, &[], v, p).unwrap();
    let mut edited = built.clone();
    let mut meta = edited.root.clone();
    meta.targets.threshold = 2;
    edited.next_state.root_bytes = sign_payload(&serialize_root(&meta), &[&a, &b]);
    edited.root.targets = role_keys(1, &[&t]);
    row!("edited", verify_release(&edited, now, None, &tg, v, p));
    for (name, len) in [("empty", 0), ("oversized", 9000)] {
        let mut r = built.clone();
        r.next_state.root_bytes = vec![1; len];
        row!(name, verify_release(&r, now, None, &tg, v, p));
    }
    let mut r = built.clone();
    r.counts.total_sig_checks = usize::MAX - 1;
    r.counts.root_steps = usize::MAX;
    r.counts.root_sig_checks = usize::MAX;
    row!("counts", verify_release(&r, now, None, &tg, v, p));
    let mut r = built.clone();
    r.root.targets.keys.splice(
        0..0,
        vec![
            PublicKeyEntry {
                key_id: "foreign".into(),
                public_key: [0; 32]
            };
            40
        ],
    );
    r.root.version = 9;
    r.root.domain.clear();
    row!("long-role", verify_release(&r, now, None, &tg, v, p));
    r.root.targets.threshold = 2;
    row!("long-role-two-needed", verify_release(&r, now, None, &tg, v, p));
    r.root.targets.threshold = 0;
    row!("threshold-zero-signed", verify_release(&r, now, None, &tg, v, p));
    r.root.targets.keys.clear();
    row!("empty-role", verify_release(&r, now, None, &tg, v, p));
    r.root.expires_at = 101;
    row!("root-expires-now", verify_release(&r, now, None, &tg, v, p));
    r.root.expires_at = 102;
    row!("root-expires-next", verify_release(&r, now, None, &tg, v, p));
    // An id that is not the hash of the key beside it, and one id held twice.
    let mut r = built.clone();
    r.root.targets = RoleKeys {
        threshold: 1,
        keys: vec![PublicKeyEntry {
            key_id: pub_entry(&t).key_id,
            public_key: pub_entry(&u).public_key,
        }],
    };
    row!("id-beside-other-key", verify_release(&r, now, None, &tg, v, p));
    r.root.targets = RoleKeys {
        threshold: 2,
        keys: vec![pub_entry(&t), pub_entry(&t)],
    };
    row!("id-held-twice", verify_release(&r, now, None, &tg, v, p));
    let auto = make_root(1, 100, 2000, automated, &[&a, &b], &[&t, &u], &[&z], &[&a, &b]);
    let auto = verify_root_chain(&initial_state(auto, 100), now, &[], v, p).unwrap();
    let mut r = auto.clone();
    r.next_state.timestamp_seq_floor = 4;
    r.root.timestamp.keys.push(PublicKeyEntry {
        key_id: "foreign".into(),
        public_key: [9; 32],
    });
    r.next_state.timestamp_floor_keys = Some(vec!["foreign".into()]);
    row!("foreign-overlap", verify_release(&r, now, Some(&stamp), &tg, v, p));
    r.next_state.timestamp_seq_floor = 0;
    row!("foreign-union", verify_release(&r, now, Some(&stamp), &tg, v, p));
    r.next_state.timestamp_floor_keys = None;
    r.next_state.timestamp_seq_floor = 3;
    row!("unknown-epoch-kept", verify_release(&r, now, Some(&stamp), &tg, v, p));

    // Two faults at once: Rust reports the one it checks first.
    let s = initial_state(head, 100);
    let wide = make_targets(1, 100, 500, "a", &[&t]);
    row!("span-over-and-expired", verify_update(&s, Some(600), &[], None, &wide, v, p));
    let exact = make_targets(1, 100, 400, "a", &[&t]);
    row!("span-at-bound-live", verify_update(&s, Some(399), &[], None, &exact, v, p));
    row!("span-at-bound-expired", verify_update(&s, Some(400), &[], None, &exact, v, p));
    let over = make_targets(1, 100, 401, "a", &[&t]);
    row!("span-past-bound", verify_update(&s, Some(399), &[], None, &over, v, p));
    let unsigned_wide = make_targets(1, 100, 500, "a", &[&z]);
    row!("unsigned-and-span-over", verify_update(&s, now, &[], None, &unsigned_wide, v, p));
    let future_unsigned = make_targets(1, 402, 500, "a", &[&z]);
    row!("future-and-unsigned", verify_update(&s, now, &[], None, &future_unsigned, v, p));
    let at_skew = make_targets(1, 401, 500, "a", &[&t]);
    row!("issued-at-skew", verify_update(&s, now, &[], None, &at_skew, v, p));
    let mut floor = s.clone();
    floor.targets_seq_floor = 2;
    row!("expired-and-rolled-back", verify_update(&floor, Some(400), &[], None, &exact, v, p));
    let s = auto.next_state.clone();
    let wide_stamp = make_timestamp(3, 100, 401, 1, &tg, &[&t]);
    row!("stamp-span-over-and-unsigned", verify_update(&s, now, &[], Some(&wide_stamp), &tg, v, p));
    let unsigned_stamp = make_timestamp(3, 100, 300, 1, &tg, &[&t]);
    row!("stamp-unsigned-and-expired", verify_update(&s, Some(300), &[], Some(&unsigned_stamp), &tg, v, p));
    let mut floor = s.clone();
    floor.timestamp_seq_floor = 4;
    row!("stamp-expired-and-rolled-back", verify_update(&floor, Some(300), &[], Some(&stamp), &tg, v, p));
    row!("stamp-expires-next", verify_update(&s, Some(299), &[], Some(&stamp), &tg, v, p));
    let other = make_targets(2, 100, 300, "b", &[&t]);
    let binds_other = make_timestamp(3, 100, 300, 1, &other, &[&z]);
    row!("binding-hash", verify_update(&s, now, &[], Some(&binds_other), &tg, v, p));
    let binds_both = make_timestamp(3, 100, 300, 2, &other, &[&z]);
    row!("binding-sequence-first", verify_update(&s, now, &[], Some(&binds_both), &tg, v, p));
    let mut floor = s.clone();
    floor.targets_seq_floor = 2;
    row!("binding-and-rolled-back", verify_update(&floor, now, &[], Some(&binds_other), &tg, v, p));
    row!("targets-expired-and-binding", verify_update(&s, Some(300), &[], Some(&make_timestamp(3, 100, 400, 2, &tg, &[&z])), &tg, v, p));
    rows
}
