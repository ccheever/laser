// Keep the full long-list stream beside the reference. The portable
// replay also stores a bounded prefix of each case for the three builds.
#[cfg(test)]
fn trace_call(
    r: &Measurement<'_>,
    before: u32,
    hit: bool,
    metrics: Metrics,
    len: usize,
    now: u32,
    last: u32,
) {
    let thread = std::thread::current();
    let name = thread.name().unwrap_or("");
    if !name.starts_with("measure::tests::") {
        return;
    }
    use crate::ah_native::k;
    use crate::ah_text_marshal::{bits, rows};
    use std::io::Write;
    thread_local! {
        static MIRROR: RefCell<(Vec<u32>,Vec<u8>)> = RefCell::new((vec![0;40964],vec![]));
    }
    let (text, styles, offer, width) = rows(r);
    let mut key = vec![0; 32 + text.len() + 14 * r.runs.len()];
    let n =
        k::ah_measure_measure_paragraph(&text, &styles, offer, width, &mut key, &mut [0]).unwrap();
    key.truncate(usize::try_from(n).unwrap());
    MIRROR.with(|m| {
        let (table, bytes) = &mut *m.borrow_mut();
        if before == 0 {
            table.fill(0);
            bytes.clear()
        }
        table[0] = before;
        let mut got = [0; 3];
        let status = k::ah_measure_lookup(table, bytes, &key, &mut got).unwrap();
        assert_eq!(status, hit as i32, "{name} clock {before} key {key:?}");
        if hit {
            assert_eq!(got, bits(metrics), "{name} clock {before} key {key:?}");
        } else {
            let size = f32::from_bits(u32::from_le_bytes(key[0..4].try_into().unwrap()));
            let line = f32::from_bits(u32::from_le_bytes(key[16..20].try_into().unwrap()));
            let limit = u32::from_le_bytes(key[24..28].try_into().unwrap());
            assert!(k::ah_measure_fixed(
                &text,
                size.to_bits(),
                line.to_bits(),
                limit,
                cfg!(target_arch = "aarch64"),
                &mut got
            )
            .unwrap());
            assert_eq!(got, bits(metrics), "{name} clock {before} key {key:?}");
            bytes.resize(table[3] as usize + key.len(), 0);
            assert_eq!(k::ah_measure_insert(table, bytes, &key, &got).unwrap(), 1);
        }
        assert_eq!(
            &table[..3],
            &[now, last, len as u32],
            "{name} clock {before} key {key:?}"
        );
    });
    let path = std::env::var("AH_CACHE_LOG").unwrap();
    let mut log = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    writeln!(log, "{name} {before} {} {now} {last} {len}", hit as u8).unwrap();
}
