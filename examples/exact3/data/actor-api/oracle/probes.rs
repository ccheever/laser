use exact_data_actor_api as stock;
use std::collections::BTreeMap;
fn main() {
    let max = u32::MAX as usize;
    assert_eq!(port::table_length(max).unwrap(), u32::MAX);
    assert!(matches!(port::table_length(max + 1),
        Err(port::ActorError::BudgetExceeded {field: "actor_predicate_bytes", value, limit})
        if value == max + 1 && limit == max));
    let mut d = port::ActorDoor::new("p", 1, 1, port::DecodeBudget::default());
    let mut r = stock::ActorDoor::new("p", 1, 1, stock::DecodeBudget::default());
    assert_eq!(d.finish_open_handle(37), r.finish_open_handle(37));
    assert_eq!(d.open_handle_count(), r.open_handle_count());
    let t = port::StrictState::begin(port::DurableOpId(17));
    let u = stock::StrictState::begin(stock::DurableOpId(17));
    assert_eq!(format!("{t:?}"), format!("{u:?}"));
    assert_eq!(
        format!("{:?}", t.authorize_external_attempt()),
        format!("{:?}", u.authorize_external_attempt())
    );
    let budget = || stock::BudgetError {
        field: "items",
        value: 7,
        limit: 6,
    };
    assert_eq!(
        format!("{:?}", port::ActorError::from(budget())),
        format!("{:?}", stock::ActorError::from(budget()))
    );
    let smoke = std::env::args().nth(1).unwrap() == "smoke";
    let mut state = 731u64;
    let mut count = 0;
    let mut invalid = 0;
    for i in 0..if smoke { 1 } else { 1_000_000 } {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let bytes = [
            (i & 255) as u8,
            (state >> 40) as u8,
            (state >> 32) as u8,
            (state >> 24) as u8,
        ];
        let raw = &bytes[..i % 5];
        let mut w = [0; 3];
        let ok = std::str::from_utf8(raw).is_ok();
        invalid += usize::from(!ok);
        let status = raw_budget(&mut w, raw, state);
        assert_eq!(status, if ok { 0 } else { 98 }, "{i} {raw:?}");
        if ok {
            assert_eq!(w, [raw.len() as u64, state, !state]);
        }
        let key = String::from_utf8_lossy(raw).into_owned();
        let other = format!("x{key}");
        let text = match i % 17 {
            0 => String::new(),
            1 => "\0\n\r\"\\\u{1f}é\u{301}".into(),
            2 => "π".repeat(i % 53),
            _ => state.to_string(),
        };
        let mut a = BTreeMap::from([(String::from("z"), String::from("extra"))]);
        let mut b = BTreeMap::new();
        if i % 7 != 0 {
            a.insert(key.clone(), text.clone());
        }
        if i % 11 != 0 {
            b.insert(
                other.clone(),
                if i % 3 == 1 { format!("{text}x") } else { text },
            );
        }
        let enabled = i % 9 != 3;
        let name = format!("p{state}");
        let sp = stock::ActorResponsePredicate {
            name: name.clone(),
            request_field: key.clone(),
            reply_field: other.clone(),
            admission: enabled,
        };
        let kp = port::ActorResponsePredicate {
            name,
            request_field: key,
            reply_field: other,
            admission: enabled,
        };
        let expected = r.check_reply_admission(&[sp], &a, &b);
        let actual = d.check_reply_admission(&[kp], &a, &b);
        assert_eq!(
            format!("{actual:?}"),
            format!("{expected:?}"),
            "i={i} {raw:?} {a:?} {b:?}"
        );
        count += 1;
    }
    assert!(smoke || invalid > 0);
    println!("{{\"reply_admission\":{count},\"budget_utf8\":{count}}}");
}
