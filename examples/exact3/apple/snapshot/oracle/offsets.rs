// Generated binding and static library are staged next to this driver.
use serde_json::Value;
use exact_apple_session::exact_snapshot_create;

fn compare(src: &[u8]) -> bool {
    let ids = [0, 1, 9, u32::MAX];
    let mut words = [u32::MAX; 12];
    let status = shot::ffi::apple_snapshot_offsets(src, &ids, &mut words).unwrap();
    let Ok(v) = serde_json::from_slice::<Value>(src) else {
        assert_ne!(status, 0, "{src:?}");
        return false;
    };
    assert_eq!(status, 0, "{src:?}");
    for (i, id) in ids.into_iter().enumerate() {
        let pair = &v[id.to_string()];
        assert_eq!(words[3 * i], id);
        for j in 0..2 {
            let expected = pair[j].as_f64().unwrap_or_default() as f32;
            assert_eq!(words[3 * i + 1 + j], expected.to_bits(), "{src:?} {id} {j}");
        }
    }
    true
}

fn main() {
    std::hint::black_box(exact_snapshot_create as unsafe extern "C" fn() -> *mut std::ffi::c_void);
    let keys = ["0", "9", "4294967295", "09", "4294967296", "\\u0039", "a", ""];
    let values = [
        "[]", "{}", "true", "null", "false", "0", "-0", "1.75", "-2e2",
        "9223372036854775808", "18446744073709551615", "-9223372036854775808",
        "1e999", "1e-999", "[3,4]", "1e39", "1e-43", "\"3\"", "{\"9\":[1]}",
        "\"\\uD800\"", "\"\\uD83D\\uDE00\"", "-3.4028235e38", "0.00000000001",
    ];
    let mut seed = 0x59cee1u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    let mut good = 0;
    let mut total = 0;
    for i in 0..1_000_000 {
        let key = keys[next() % keys.len()];
        let x = values[next() % values.len()];
        let y = values[next() % values.len()];
        let mut bytes = match i % 32 {
            0 => format!("[{x},{y}]"),
            1 => format!("{{\"9\":{x}}}"),
            2 => format!("{{\"0\":[{x}],\"0\":{y}}}"),
            3 => format!("{{\"9\":[{x},{y}],\"\\u0039\":[{y}]}}"),
            4 => format!("{{\"9\":[{},{}]}}", next(), -(next() as i32)),
            5 => {
                let n = next() % 130;
                format!("{}{}{}", "[".repeat(n), x, "]".repeat(n))
            }
            _ => format!("{{\"9\":[1,2],\n\"{key}\":[{x},{y},{}]}}", next()),
        }.into_bytes();
        if i % 7 == 0 {
            let pos = next() % bytes.len();
            bytes[pos] = i as u8;
        }
        good += compare(&bytes) as usize;
        total += 1;
    }
    // For 2^63 <= v < 2^64 adjacent f32 words differ by 2^40.
    // A half f64 step is 1024. Exercise either side of the tie on
    // both even and odd f32 significands, without truncating the grammar.
    let mut boundaries=0;
    assert!(compare(br#"{"1":[9223372586610590721,0]}"#));
    boundaries+=1;
    for i in 0..total/16 {
        let bin=((next() as u64)&0x7ffffe)|(i as u64&1);
        let mid=(1u64<<63)+(bin<<40)+(1u64<<39);
        let delta=[1023,1024,1025,0][(i/2)%4];
        let (x,y)=(mid-delta,mid+delta);
        assert!(compare(format!("{{\"1\":[{x},{y}]}}").as_bytes()));
        boundaries+=1;
    }
    println!("{total} {good} {} {boundaries}", total-good);
}
