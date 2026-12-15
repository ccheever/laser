use exact_plan::{Items, Str, Value};
use std::fs::write;
fn part(buf: &mut Vec<u8>, bytes: &[u8]) {
    buf.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
    buf.extend(bytes);
}
fn main() {
    let mut out = vec![];
    let words = ["", "a", "a\0", "abc", "é", "界", "0123456789abcdef"];
    for a in words {
        for b in words {
            let mut d = vec![0];
            let x = Str::from(a);
            let y = Str::from(b);
            part(&mut d, x.as_bytes());
            part(&mut d, y.as_bytes());
            d.push(Str::ptr_eq(&x, &y) as u8);
            d.push((x.cmp(&y) as i8 + 1) as u8);
            let z = x.clone();
            d.extend((Str::strong_count(&x) as u64).to_le_bytes());
            d.push((x.addr() == z.addr()) as u8);
            drop(z);
            d.extend((Str::strong_count(&x) as u64).to_le_bytes());
            part(&mut out, &d);
        }
    }
    for n in [0, 1, 2, 14, 15, 32, 33, 64] {
        for m in [n, n + 1] {
            let mut d = vec![1];
            let x = Items::from(vec![Value::Unit; n]);
            let y = Items::from(vec![Value::Unit; m]);
            for v in [&x, &y] {
                let mut transport = Vec::new();
                for _ in v {
                    transport.extend(4u32.to_le_bytes());
                }
                transport.extend(6u32.to_le_bytes());
                transport.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
                part(&mut d, &transport);
                d.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
            }
            d.push(Items::ptr_eq(&x, &y) as u8);
            d.push(if x == y { 1 } else { 2 });
            let z = x.clone();
            d.extend((Items::strong_count(&x) as u64).to_le_bytes());
            d.push((x.addr() == z.addr()) as u8);
            drop(z);
            d.extend((Items::strong_count(&x) as u64).to_le_bytes());
            part(&mut out, &d);
        }
    }
    write("holds.bin", out).unwrap();
}
