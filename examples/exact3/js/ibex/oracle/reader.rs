// Included in the private stock Rust module in both harvest and generation.
fn reference_read(input: &[u8], op: u32, depth: usize) -> (usize, Result<u64, String>) {
    let mut r = PlanBytesReader(input);
    let v = match op {
        0 => r.read_u8().map(u64::from),
        1 => r.read_count().map(|n| n as u64),
        2 => r.read_number().map(f64::to_bits),
        3 => r.read_str().map(|s| s.len() as u64),
        4 => r.read_list_len().map(|n| n as u64),
        5 => r.read_value_tag(depth).map(u64::from),
        _ => unreachable!(),
    };
    (
        input.len() - r.0.len(),
        v.map_err(|fault| match fault {
            RuntimeFault::BadArguments { detail } => detail,
            other => panic!("{other:?}"),
        }),
    )
}
use super::*;
use std::io::Write;
#[test]
fn reader_vectors() {
    let mut f = std::fs::File::create(std::env::var("IBX_READER").unwrap()).unwrap();
    let mut fixtures = vec![
        vec![],
        vec![0],
        vec![255],
        vec![6],
        vec![6, 0, 0, 0],
        vec![6, 0, 0, 0, 0],
        vec![6, 1, 0, 0, 0],
        vec![6, 1, 0, 0, 0, 3],
        vec![6, 255, 255, 255, 255],
        vec![0, 0, 0],
        vec![0; 4],
        vec![1, 0, 0, 0],
        vec![1, 0, 0, 0, 97],
        vec![1, 0, 0, 0, 255],
        vec![2, 0, 0, 0, 195, 169, 1],
        vec![255; 4],
        vec![0; 7],
        vec![0; 9],
    ];
    for x in [
        0.,
        -0.,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        f64::from_bits(1),
        -4.25,
    ] {
        fixtures.push(x.to_le_bytes().to_vec());
    }
    for (i, input) in fixtures.iter().enumerate() {
        let bytes = input
            .iter()
            .map(|b| format!("\\x{b:02x}"))
            .collect::<String>();
        writeln!(f,"@export_abi\npub fn test_ibx_read_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,80]=fixed_new()").unwrap();
        for (j, (op, d)) in [(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 64), (5, 65)]
            .into_iter()
            .enumerate()
        {
            let (used, v) = reference_read(input, op, d);
            writeln!(f,"\tlet r{j}=ibx_read(s: b\"{bytes}\",op: {op},depth: {d})\n\tif r{j}.used!={used}: return false").unwrap();
            match v {
                Ok(n) => writeln!(f,"\tif r{j}.fault!=0 or r{j}.value!={n}: return false").unwrap(),
                Err(e) => writeln!(f,"\tif ibx_read_error(fault: r{j}.fault,n: r{j}.value,edit dst: buf.as_mut_slice())!={} or not buf.as_slice().eq_at(0,b{e:?}): return false",e.len()).unwrap(),
            }
        }
        writeln!(f, "\treturn true").unwrap();
    }
}
