// Appended as a child of the existing state tests in a scratch Cargo tree.
// All production functions and the original test bodies are unchanged.
use super::*;
use serde_json::json;

#[test]
fn resident_vectors() {
    let mut rows = Vec::new();
    let mut seed = 0x93ed_0051_u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed
    };
    for site in [0, 1, 17, u32::MAX as u64].into_iter().chain((0..12).map(|_| next() >> 32)) {
        for id in [None, Some(0), Some(1), Some(u32::MAX - 1)] {
            let key = MountKey::new(site, id, vec!["row".into()]);
            let address = key.address;
            let wire = key.record();
            rows.push(json!(["mount", site, id, address, wire.site, wire.use_id]));
        }
    }
    let mut state = State::new(make().unwrap(), Box::new(make), None, String::new());
    let (old, current) = reissue(&mut state);
    for seen in [old, current].into_iter().flatten() {
        let ticket = seen.capability.ticket;
        let entry = Entry::Deliver(ticket, None);
        for prefix in [0, 1, u64::MAX, next()] {
            rows.push(json!(["digest", prefix, format!("{entry:?}"), entry.digest(prefix)]));
        }
    }
    for entry in [Entry::Open("/".into()), Entry::Open("/items/1".into()), Entry::Edit,
                  Entry::Event(Event::Back, None)] {
        let input = match &entry {
            Entry::Event(e, _) => format!("Event({e:?})"),
            _ => format!("{entry:?}"),
        };
        for prefix in [0, 1, u64::MAX, next()] {
            rows.push(json!(["digest", prefix, input, entry.digest(prefix)]));
        }
    }
    rows.push(json!(["digest", 0, "", crate::digest(0, b"")]));
    std::fs::write(std::env::var_os("RESIDENT_VECTORS").unwrap(),
        rows.iter().map(|r| format!("{r}\n")).collect::<String>()).unwrap();
}
