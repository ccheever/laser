include!("at_wire_queries.in");

// Compose ordinary string pools and account envelopes independently.
// Mutate tags, truncate, insert trailing data and perturb a UTF-8 field.
// Keep offsets, payloads and failures visible at the first difference.
fn wire_inputs() -> (usize, [usize;5]) {
    let mut random = Random(0xf0a7_0007_7365_6c65);
    let envelopes = include!("at_envelopes.in");
    let plan = contract::compile("component App\n  resource x = one() as shape number\n  view\n    text \"test\"\n").unwrap();
    let mut ordinary = Vec::new();
    let mut successes = [0;5];
    let mut checked = 0;
    for turn in 0..1_000_000usize {
        let tag = (turn / 32) as u8;
        if turn % 32 == 0 {
            let mut p = plan.clone();
            p.resources[0].source = exact_plan::StrId(p.strings.len() as u32);
            p.strings.push(["exactAccount","exactSignIn","query","a\0b","𝄞",""][random.index(6)]);
            let control = char::from(tag);
            p.strings.push(&format!("\n{control}wire-{turn}-{}", "é".repeat(random.index(64))));
            ordinary = p.encode();
        }
        let mut bytes = ordinary.clone();
        let mut envelope = envelopes[random.index(envelopes.len())].to_vec();
        match turn % 32 {
            0 => (),
            1 => {
                let mut account = b"EXCL".to_vec();
                account.extend(exact_plan::collection::ACCOUNT_ORIGIN_DIGEST.to_le_bytes());
                account.extend(1u32.to_le_bytes());
                account.push(tag);
                account.extend((envelope.len() as u32).to_le_bytes());
                account.extend(envelope);
                envelope = account;
                if let Some(i) = bytes.windows(5).position(|w| w==b"wire-") { bytes[i]=255; }
            }
            2 => { bytes.push(tag); envelope.push(tag); }
            3..=7 => {
                bytes.truncate(random.index(bytes.len()));
                envelope.truncate(random.index(envelope.len()));
            }
            _ => {
                for input in [&mut bytes, &mut envelope] {
                    input[random.index(4)] = tag;
                    input.truncate(random.index(40));
                    for _ in 0..random.index(12) { input.push(random.index(256) as u8); }
                }
            }
        }
        macro_rules! compare {
            ($slot:expr,$data:expr,$reference:expr,$actual:expr) => {{
                let want = $reference.map_err(|e|e.to_string());
                let got = $actual.map_err(|e|e.to_string());
                assert_eq!(got,want,"{} turn={turn} bytes={:02x?}",stringify!($reference),$data);
                successes[$slot] += usize::from(want.is_ok());
            }}
        }
        compare!(0,bytes,app_sources(&bytes),wire_candidate::app_sources(&bytes));
        compare!(1,bytes,required_links(&bytes).map(link_words),wire_candidate::required_links(&bytes).map(link_words));
        compare!(2,bytes,swift_registry(&bytes),wire_candidate::swift_registry(&bytes));
        compare!(3,envelope,wire_control::OriginCollection::for_envelope(&envelope).map(|v|v as u32),
            wire_candidate::OriginCollection::for_envelope(&envelope).map(|v|v as u32));
        compare!(4,envelope,swift_origin_registry(&envelope),wire_candidate::swift_origin_registry(&envelope));
        checked += 1;
    }
    (checked,successes)
}
