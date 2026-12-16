#![allow(dead_code)]
use serde_json::Value;
mod original;
#[cfg(sweep)]
#[path = "abi/face_read.rs"]
mod reader;
#[cfg(sweep)]
#[path = "abi/values.rs"]
mod values;
fn answer(s: &[u8]) -> Result<String, String> {
    serde_json::from_slice::<Value>(s)
        .map(|v| original::canonical(&v))
        .map_err(|e| e.to_string())
}
#[cfg(not(sweep))]
fn main() {
    fn hex(s: &[u8]) -> String {
        if s.is_empty() {
            return "-".into();
        }
        s.iter().map(|b| format!("{b:02x}")).collect()
    }
    for s in [
        "",
        "{}",
        "\"\"",
        r#"{"":"","a":"v","":{}}"#,
        r#"{"a":[{"x":0},false],"b":{"y":2},"a":""}"#,
        "[]",
        "true",
        "false",
        "null",
        "-0",
        "7",
        "-10",
        "0.001",
        "18446744073709551615",
        r#"{"digest":{},"digest":[]}"#,
        r#"{"digest":[],"d\u0069gest":{}}"#,
        r#"{"digest":{},"digest":[}"#,
        "1e400",
        "{",
        "[",
        "{\n \n",
        "[1,]",
        "false1",
        "1.3e+",
        "\"",
        r#"{"title":"Z","title":"A","doors":["a",null,1,false,true]}"#,
        r#"{"a":{"z":true},"x":[{"x":4}],"\u0061":[1,2],"x":42}"#,
        r#"{"a":1,"b":{"nested":"yes"},"a":null,"c":{"z":1}}"#,
        r#"{"name":"\uD83C\uDF31","digest":"\n\t\"","\u0000":-9}"#,
        r#"{"t":"\uD900"}"#,
        r#"{"s":"\x3F"}"#,
        r#"{"x":..}"#,
        &format!("{}0{}", "[".repeat(127), "]".repeat(127)),
        &format!("{}0{}", "[".repeat(128), "]".repeat(128)),
    ]
    .into_iter()
    .map(str::as_bytes)
    .chain([&b"\"\xff\""[..], &b"\x80"[..], &b"{\"\xff\":null}"[..]])
    {
        let res = answer(s);
        let ok = u32::from(res.is_ok());
        let reply = res.unwrap_or_else(|e| e);
        println!("{}\t{ok}\t{}", hex(s), hex(reply.as_bytes()));
    }
}
#[cfg(sweep)]
fn main() {
    let mut seed = 0x5eada647u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as usize % n
    };
    let names = [
        "doors",
        "parameters",
        "title",
        "description",
        "digest",
        "🚪",
        "a",
        "",
        "\n",
        "\0",
        "é",
    ];
    let scalars = [
        "null",
        "true",
        "false",
        "[]",
        "{}",
        "-0",
        "3.141592653589793",
        "2e309",
        "1e-500",
        "18446744073709551615",
        "-9223372036854775808",
        "1.e0",
        "-",
        "0.1e+2",
        r#""\udaff""#,
        r#""\u000a🚪""#,
        r#""\ud800\udf11""#,
    ];
    let mut total = 0;
    let mut malformed = 0;
    let mut invalid = 0;
    for i in 0..1_000_000 {
        let key = serde_json::to_string(names[next(names.len())]).unwrap();
        let k2 = serde_json::to_string(names[next(names.len())]).unwrap();
        let token = scalars[next(scalars.len())];
        let mut item = match next(6) {
            0 => format!("{{{key}:null,{k2}:[{token}],{key}:true}}"),
            1 => format!("{{{key}:{{{k2}:[0,{token}]}}}}"),
            2 => format!("[{token},\r\n\t{key}]"),
            3 => format!("{{{key}:{token}}}"),
            4 => format!("{{{key}:[{token},{k2}],\"title\":{key}}}"),
            _ => token.to_owned(),
        };
        let depth = if i % 1531 == 0 {
            120 + next(16)
        } else {
            next(5)
        };
        for j in 0..depth {
            item = if j % 2 == 0 {
                format!("[{item}]")
            } else {
                format!("{{\"nested\":{item}}}")
            };
        }
        let mut s = item.into_bytes();
        let k = next(s.len() + 1);
        match next(11) {
            0 => s.truncate(k),
            1 => s.insert(k, next(256) as u8),
            2 if k < s.len() => s[k] = next(256) as u8,
            3 => s.push(b'!'),
            _ => (),
        }
        invalid += usize::from(std::str::from_utf8(&s).is_err());
        let expected = answer(&s);
        malformed += usize::from(expected.is_err());
        let mut rows = vec![0; s.len() * 6];
        let mut buf = vec![0; s.len()];
        let mut err = [0; 128];
        let mut used = [0; 2];
        let n = reader::cli_face_value(&s, &mut rows, &mut buf, &mut err, &mut used).unwrap();
        let actual = if n <= -10 {
            Err(std::str::from_utf8(&err[..(-10 - n) as usize])
                .unwrap()
                .to_owned())
        } else {
            assert!(n > 0, "{i} {s:?} {n}");
            rows.truncate(n as usize);
            let mut dst = vec![0; s.len() * 8 + 32];
            let mut stack = vec![0; rows.len()];
            let mut order = vec![0; rows.len() / 6];
            let mut temp = order.clone();
            let count = values::cli_canonical(
                false, &rows, &buf, &mut stack, &mut order, &mut temp, &mut dst,
            )
            .unwrap();
            assert!(count >= 0, "{i} {s:?} {count}");
            Ok(std::str::from_utf8(&dst[..count as usize])
                .unwrap()
                .to_owned())
        };
        assert_eq!(expected, actual, "input {i} {s:?}");
        total += 1;
    }
    println!("seed 5eada647 face_read {total} errors {malformed} invalid {invalid}");
}
