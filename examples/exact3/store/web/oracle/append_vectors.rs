include!("publish_vectors.rs");
pub(super) fn cases() {
    publications();
    use super::{case, example, Fixture};
    let mut native = example();
    let p = native.parts.as_mut().unwrap();
    let mut fixture = Fixture::new();
    let mut i = 0;
    for start in [0, 1, 1025, 4095, 4096, 4097, 8192, 9000] {
        for mask in 0..4 {
            let mut out = p.appends(0, 100);
            out.seal = 8192;
            out.file = if start == 0 { 0 } else { 10 };
            out.end = p.start(start);
            out.spares = [(mask & 1 != 0).then_some(11), (mask & 2 != 0).then_some(12)];
            case("appendplaces", i);
            i += 1;
            println!("\tvar s: FixedArray[u64,9]=fixed_new()\n\tvar touched: FixedArray[u32,4]=fixed_new()\n\ts[0]={}\n\ts[1]=sw_append_start(end: {start}, below: false)\n\ts[2]={}\n\ts[3]={}\n\ts[4]=8192",out.file,out.spares[0].map_or(0,|v|v+1),out.spares[1].map_or(0,|v|v+1));
            println!("\tif s[1]!={}: return false", out.end);
            for (index, n) in [
                if start == 1025 { 5000 } else { 4096 },
                0,
                1,
                5000,
                3,
                20000,
            ]
            .into_iter()
            .enumerate()
            {
                let result = out.place(&mut fixture, n);
                let op = if matches!(result, Err(Refusal::Full)) {
                    6
                } else {
                    0
                };
                println!("\tif sw_append_place(edit s: s.as_mut_slice(), length: {n}, inline_stage: false)!={op}: return false");
                println!(
                    "\tif s[0]!={} or s[1]!={} or s[5]!={}: return false",
                    out.file, out.end, out.overrun
                );
                let Ok((file, at)) = result else {
                    break;
                };
                let old = out.touched.len();
                let cause = [Cause::Table, Cause::Part, Cause::Value][index % 3];
                out.placed(file, at, n, cause);
                let id = out.touched.iter().position(|&(f, _)| f == file).unwrap();
                println!("\tif sw_append_done(edit s: s.as_mut_slice(), touched: touched.as_slice().take({old}), cause: {}, length: {n})!={id}: return false",cause as u32);
                println!("\ttouched[{id}]={file}\n\tif s[1]!={} or s[6]!={} or s[7]!={} or s[8]!={}: return false",out.end,out.written[0],out.written[1],out.written[2]);
            }
            println!(
                "\treturn sw_append_total(written: s.as_slice().tail(6), apart: 0)=={}",
                out.total()
            );
        }
    }
    for (i, key) in [1, 8, 1024].into_iter().enumerate() {
        let mut c = Charge::default();
        case("appendcost", i);
        println!("\tvar used: FixedArray[u64,1]=fixed_new()");
        for n in [0, 4092 - 2 * (key + 6), 1, 19, 4000, 299, 0] {
            let bytes = c.of(&vec![9; key], Some(&vec![7; n]));
            println!("\tif sw_append_cost(edit used: used.as_mut_slice(), key: {key}, value: {n})!={bytes} or used[0]!={}: return false",c.used);
        }
        println!("\treturn true");
    }
}
