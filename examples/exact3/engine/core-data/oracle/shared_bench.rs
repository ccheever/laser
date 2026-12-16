use exact_core_data::{
    host_facts::HostFacts,
    kept::{KeptEntry, KeptImage},
};
use exact_plan::Value;
use std::{hint::black_box, time::Instant};
mod k {
    include!(env!("CD_SHARED"));
}

type Span = (u32, u32);
fn store(pool: &mut Vec<u8>, data: &[u8]) -> Span {
    let start = pool.len();
    pool.extend_from_slice(data);
    (start as u32, data.len() as u32)
}
fn read(pool: &[u8], range: Span) -> &[u8] {
    &pool[range.0 as usize..][..range.1 as usize]
}

// Same arena payloads and borrowed lookup rules, on the one-entry input.
#[inline(never)]
fn paired(key: &[u8; 32], n: u32) -> u64 {
    let mut pool = Vec::new();
    let account = store(&mut pool, b"A");
    let rows = vec![[
        store(&mut pool, b"feed"),
        store(&mut pool, key),
        store(&mut pool, &[0, 0, 0, 0, 0, 0, 0, 0, 128]),
        store(&mut pool, b"tag"),
        store(&mut pool, b"now"),
    ]];
    let get = |pool: &[u8]| {
        assert_eq!(read(pool, account), b"A");
        let i = rows
            .binary_search_by(|e| read(pool, e[0]).cmp(b"feed"))
            .unwrap();
        assert_eq!(read(pool, rows[i][1]), key);
        read(pool, rows[i][2])[8] as u64
    };
    if n == 1 {
        return get(&pool);
    }
    let facts = store(&mut pool, b"en-USUTCembedded");
    let mut views = vec![0u32; 34];
    turns(n, &mut views, || get(&pool), read(&pool, facts)[0])
}

#[inline(never)]
fn shipping(key: &[u8; 32], n: u32) -> u64 {
    let mut image = KeptImage::for_account("A".into());
    image.entries.insert(
        "feed".into(),
        KeptEntry {
            key: *key,
            value: Value::Number(-0.),
            etag: Some("tag".into()),
            last_modified: Some("now".into()),
        },
    );
    let get = || {
        assert_eq!(image.account_key.as_deref(), Some("A"));
        let row = image.entries.get("feed").unwrap();
        assert_eq!(row.key, *key);
        row.value.as_number().unwrap().to_bits() >> 56
    };
    if n == 1 {
        return get();
    }
    let f = HostFacts::default();
    let mut views = vec![0u32; 34];
    turns(n, &mut views, get, f.locale.as_bytes()[0])
}

fn turns(n: u32, views: &mut [u32], get: impl Fn() -> u64, locale: u8) -> u64 {
    let mut sample = [0u32; 34];
    let mut total = 0;
    for i in 0..n {
        sample[0] = i;
        views.copy_from_slice(&sample);
        total += get() + u64::from(views[0]);
    }
    total + 42 + u64::from(locale)
}

fn sample(mode: usize, n: u32) -> (u128, u64) {
    let loops = if n == 1 { 20_000 } else { 500 };
    let mut key = [36; 32];
    let mut sum = 0;
    let start = Instant::now();
    for i in 0..loops {
        key[31] = i as u8;
        let input = black_box(&key);
        let value = match mode {
            0 | 3 => paired(input, n),
            1 => k::cd_shared_measure(input, n).unwrap(),
            2 => shipping(input, n),
            _ => unreachable!(),
        };
        sum += black_box(value);
    }
    (start.elapsed().as_nanos(), sum)
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        let n = std::env::args().nth(2).unwrap().parse().unwrap();
        println!("{}", sample(mode.parse().unwrap(), n).1);
        return;
    }
    println!("turns,round,paired_ns,k_ns,shipping_ns,repeat_ns,checksum");
    for n in [1, 256] {
        let expected = sample(0, n).1;
        for mode in 1..4 {
            assert_eq!(sample(mode, n).1, expected);
        }
        for round in 0..15 {
            let mut row = [0; 4];
            for j in 0..4 {
                let index = (round + j) % 4;
                let (ns, sum) = sample(index, n);
                assert_eq!(sum, expected);
                row[index] = ns;
            }
            println!(
                "{n},{round},{},{},{},{},{expected}",
                row[0], row[1], row[2], row[3]
            );
        }
    }
}
