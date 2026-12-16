// The two large shapes measured by the independent audit. Timing is
// diagnostic only. Membership, ordering, credit and overflow are gates.
include!(env!("BINDINGS"));
use std::collections::BTreeSet;
use std::time::Instant;
fn main() {
    for size in [5000, 20000, 40000] {
        let urls: Vec<_> = (0..size).rev().map(|i| format!("/item/{i}")).collect();
        let mut data = Vec::new();
        let mut ends = vec![0];
        for s in urls.iter().chain(&urls) {
            data.extend_from_slice(s.as_bytes());
            ends.push(data.len() as u32);
        }
        let now = Instant::now();
        let seen: BTreeSet<_> = urls.iter().collect();
        let lost: Vec<_> = urls
            .iter()
            .enumerate()
            .filter(|(_, s)| !seen.contains(s))
            .map(|(i, _)| i as u32)
            .collect();
        let stock = now.elapsed().as_nanos();
        let mut ids = vec![0; size];
        let now = Instant::now();
        let n = ffi::web_pages_continuity(&data, &ends, size as u32, (2 * size) as u32, &mut ids)
            .unwrap();
        let elapsed = now.elapsed().as_nanos();
        assert_eq!(&ids[..n as usize], lost.as_slice());
        println!("continuity {size} {stock} {elapsed} {n}");
    }
    let mut seen = BTreeSet::new();
    let mut bytes = vec![];
    let mut ends = vec![0];
    for i in 0..200000 {
        let s = format!("/existing/{i}");
        bytes.extend_from_slice(s.as_bytes());
        ends.push(bytes.len() as u32);
        seen.insert(s);
    }
    let mut index = vec![0; 524289];
    let mut state = [0, 4096];
    let mut time = 0;
    let mut stock = 0;
    for i in 0..4099 {
        let url = match i {
            4096 => "/existing/199999".to_string(),
            4097 => "/new/0".to_string(),
            _ => format!("/new/{i}"),
        };
        let start = Instant::now();
        let expected = if seen.contains(&url) {
            0
        } else if seen.len() >= 204096 {
            -1
        } else {
            seen.insert(url.clone());
            1
        };
        stock += start.elapsed().as_nanos();
        let before = bytes.len();
        bytes.resize(before + url.len(), 0);
        ends.push(0);
        let start = Instant::now();
        let code = ffi::web_pages_admit(
            url.as_bytes(),
            &mut bytes,
            &mut ends,
            &mut state,
            &mut index,
        )
        .unwrap();
        time += start.elapsed().as_nanos();
        assert_eq!(code, expected, "{url}");
        if code != 1 {
            bytes.truncate(before);
            ends.pop();
        }
        assert_eq!(state[0] as usize, seen.len() - 200000);
        assert_eq!(ends.last().copied(), Some(bytes.len() as u32));
    }
    println!("admit 200000 {stock} {time} {}", state[0]);
}
