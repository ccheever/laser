use super::*;
use rows::Rows;
use std::collections::BTreeMap;
use std::ops::Bound;

include!(env!("SW_ROWS"));

type Edit = (Vec<u8>, Option<Vec<u8>>);

fn room() {
    let mut rows = Rows::default();
    codecs::case("room", 0);
    println!(
        "\tvar s: FixedArray[u64, 3]=fixed_new()\n\tvar free: FixedArray[u32, 32]=fixed_new()"
    );
    for (i, size) in [
        30, 5000, 44, 4320, 500, 40_000, 8100, 1024, 65_539, 15, 262_144, 4096, 250_000, 41, 131072,
    ]
    .into_iter()
    .enumerate()
    {
        let before = rows.buffers.len();
        let index = rows.room(size);
        let b = &mut rows.buffers[index];
        b.resize(b.len() + size, 1);
        let capacity = if index == before { b.capacity() } else { 0 };
        println!("\tlet available{i}=free[as_u32(s[1])]");
        println!("\tif sw_rows_room(edit state: s.as_mut_slice(), size: {size}, count: {before}, available: available{i})!={index}: return false");
        println!(
            "\tif s[2]!={capacity}: return false\n\tfree[{index}]={}",
            b.capacity() - b.len()
        );
    }
    println!("\treturn true");
}

fn ordered(i: usize, items: Vec<Edit>) {
    let mut rows = Rows::default();
    let mut offsets = BTreeMap::new();
    let mut data = Vec::new();
    let mut edits = Vec::new();
    let mut prefix = Vec::new();
    for (key, value) in items {
        offsets.insert(key.clone(), u32::try_from(data.len()).unwrap());
        edits.extend(u32::try_from(data.len()).unwrap().to_le_bytes());
        edits.extend(u32::try_from(key.len()).unwrap().to_le_bytes());
        edits.extend(
            value
                .as_ref()
                .map_or(u32::MAX, |v| u32::try_from(v.len()).unwrap())
                .to_le_bytes(),
        );
        let mut first = [0; 8];
        let n = 8.min(key.len());
        first[..n].copy_from_slice(&key[..n]);
        prefix.extend(first);
        let index = rows.room(key.len() + value.as_ref().map_or(0, Vec::len));
        rows.buffers[index].extend(&key);
        rows.buffers[index].extend(value.as_deref().unwrap_or_default());
        rows.gather(index, key.len(), value.as_ref().map(Vec::len));
        data.extend(key);
        data.extend(value.unwrap_or_default());
    }
    rows.order();
    let compares = rows.work[2].get();
    let moves = rows.work[3].get();
    let want: Vec<_> = rows
        .range(Bound::Unbounded, Bound::Unbounded)
        .flat_map(|(k, _)| offsets[k].to_le_bytes())
        .collect();
    codecs::case("order", i);
    println!(
        "\treturn sw_test_rows(data: {}, edits: {}, want: {}, max_key: {}, puts: {}, prefixes: {}, compares: {compares}, moves: {moves})",
        literal(&data),
        literal(&edits),
        literal(&want),
        rows.max_key(),
        rows.put_bytes,
        literal(&prefix)
    );
}

fn split(i: usize, new: u16, count: u16) {
    let mut rows = Rows::default();
    let mut data = Vec::new();
    for n in 0u16..count {
        let k = (2 * n).to_be_bytes();
        data.extend(k);
        rows.apply(&k, None);
    }
    let key = new.to_be_bytes();
    let start = data.len();
    let before = rows.work[3].get();
    rows.apply(&key, Some(&[17, 22]));
    let moves = rows.work[3].get() - before;
    data.extend(key);
    data.extend([17, 22]);
    let want: Vec<_> = rows
        .range(Bound::Unbounded, Bound::Unbounded)
        .flat_map(|(k, _)| k.iter().copied())
        .collect();
    codecs::case("split", i);
    println!("\tvar h: FixedArray[u32, 2048]=fixed_new()\n\tvar l: FixedArray[u32, 4]=fixed_new()\n\tvar c: FixedArray[u32, 6]=fixed_new()\n\tvar p: FixedArray[u32, 6]=fixed_new()");
    println!(
        "\tlet data={}\n\tlet want={}\n\tlet key={}\n\tl[1]={count}",
        literal(&data),
        literal(&want),
        literal(&key)
    );
    println!("\tfor j in 0..<{count}:\n\t\th[4*j+1]=2*j\n\t\th[4*j+2]=2\n\t\th[4*j+3]=SW_NONE");
    println!("\tlet at=sw_test_seek(leaves: l.as_slice().take(2), rows: h.as_slice(), data:, key:, after: false, edit c: c.as_mut_slice())");
    println!("\tvar same=false\n\tif at!=SW_NONE: same=sw_rows_get(key:, found: data.tail(2*at).take(2))");
    println!("\tlet n=sw_rows_plan(edit p: p.as_mut_slice(), leaves: l.as_slice().take(2), leaf: c[3], place: c[4], same:)");
    println!("\tvar row: FixedArray[u32, 4]=fixed_new()\n\trow[1]={start}\n\trow[2]=2\n\trow[3]=2");
    println!("\tif not sw_rows_link(edit p: p.as_mut_slice(), edit leaves: l.as_mut_slice().take_mut(2*n), edit handles: h.as_mut_slice().take_mut(1024*n), row: row.as_slice(), same:, lose: false): return false");
    println!(
        "\tif p[5]!={moves} or n!={}: return false",
        want.len().div_ceil(512)
    );
    println!("\tvar ends: FixedArray[u32, 4]=fixed_new()\n\tends[2]=n\n\tvar lo: u32=0\n\tvar hi: u32={}",want.len()/2);
    println!("\twhile lo<hi:\n\t\tlet reverse=(lo+hi)%3==0\n\t\tlet index=sw_rows_next(edit ends: ends.as_mut_slice(), leaves: l.as_slice().take(2*n), reverse:)\n\t\tif index==SW_NONE: return false\n\t\tvar pos=lo\n\t\tif reverse:\n\t\t\thi-=1\n\t\t\tpos=hi\n\t\telse:\n\t\t\tlo+=1\n\t\tlet offset=h[index*4+1]\n\t\tif data.read_u16_le(offset)!=want.read_u16_le(2*pos): return false");
    println!("\treturn sw_rows_next(edit ends: ends.as_mut_slice(), leaves: l.as_slice().take(2*n), reverse: false)==SW_NONE");
}

fn puts() {
    codecs::case("puts", 0);
    println!("\tvar counts: FixedArray[u32, 41]=fixed_new()\n\tvar total: u64=0\n\tvar n: u32=0");
    let mut rows = Rows::default();
    for (i, (k, value)) in [
        (4, Some(12)),
        (1, Some(0)),
        (40, Some(3)),
        (4, Some(17)),
        (40, None),
        (4, None),
        (1, None),
        (3, None),
    ]
    .into_iter()
    .enumerate()
    {
        let key = vec![7; k];
        let prior = rows
            .get(&key)
            .flatten()
            .map_or(u32::MAX, |v| u32::try_from(v.len()).unwrap());
        let bytes = value.map(|n| vec![11; n]);
        let val = value.map_or(u32::MAX, |n| u32::try_from(n).unwrap());
        rows.apply(&key, bytes.as_deref());
        println!(
            "\ttotal=sw_rows_put_bytes(before: total, key: {k}, prior: {prior}, value: {val})"
        );
        println!("\tlet old{i}=n\n\tn=sw_rows_puts(edit counts: counts.as_mut_slice().take_mut(old{i}), key: {k}, prior: {prior}, value: {val})");
        println!("\tif n==SW_NONE: n=sw_rows_puts(edit counts: counts.as_mut_slice().take_mut({}), key: {k}, prior: {prior}, value: {val})",k+1);
        println!(
            "\tif total!={} or sw_rows_max_key(n)!={}: return false",
            rows.put_bytes,
            rows.max_key()
        );
    }
    println!("\treturn n==0");
}

fn existing(repeat: bool) {
    let mut t = Rows::default();
    let mut gather = |key: u8, value: Option<u8>| {
        let i = t.room(1 + usize::from(value.is_some()));
        t.buffers[i].push(key);
        t.buffers[i].extend(value);
        t.gather(i, 1, value.map(|_| 1));
    };
    if repeat {
        gather(b'b', Some(b'1'));
        gather(b'a', None);
        t.order();
    } else {
        t.apply(b"m", Some(b"1"));
        let i = t.room(2);
        t.buffers[i].extend(b"a2");
        t.gather(i, 1, Some(1));
    }
    t.order();
    let edits = t
        .range(Bound::Unbounded, Bound::Unbounded)
        .collect::<Vec<_>>();
    let want: Vec<u8> = edits
        .iter()
        .flat_map(|(k, v)| [k[0], v.map_or(0, |v| v[0])])
        .collect();
    if repeat {
        assert_eq!(t.get(b"b"), Some(Some(b"1".as_slice())));
    } else {
        let _ = (t.get(b"m"), t.get(b"a"));
    }
    codecs::case("existing", usize::from(repeat));
    println!("\treturn sw_b_existing(repeat: {repeat}, data: {}, want: {}, puts: {}, max_key: {}, compares: {}, moves: {})",
             literal(&t.buffers[0]), literal(&want), t.put_bytes, t.max_key(), t.work[2].get(), t.work[3].get());
}

pub fn tests() {
    existing(false);
    existing(true);
    probes();
    replay_inputs();
    ordered(
        13,
        vec![
            (vec![0; 1024], Some(vec![])),
            (vec![0; 1023], None),
            (vec![0; 1024], None),
        ],
    );
    ordered(
        14,
        vec![
            (vec![255; 8], Some(vec![1])),
            (vec![255; 8], Some(vec![])),
            (vec![0, 255], None),
        ],
    );
    room();
    puts();
    for (i, key) in [1, 127, 253, 255, 257, 509, 511, 128]
        .into_iter()
        .enumerate()
    {
        split(i, key, 256);
    }
    split(8, 255, 255);
    split(9, 511, 255);
    for (i, seq) in [
        vec![1, 2, 3, 4],
        vec![1, 1, 1, 1],
        vec![1, 2, 1, 4, 0, 1, 0, 2],
        vec![7, 6, 5, 4, 3, 2, 1],
    ]
    .into_iter()
    .enumerate()
    {
        ordered(
            i,
            seq.into_iter()
                .map(|n| (vec![n], Some(vec![12; n as usize])))
                .collect(),
        );
    }
    ordered(
        4,
        vec![
            (vec![0; 9], Some(vec![1])),
            (vec![0; 8], None),
            (vec![0; 10], Some(vec![])),
            (vec![0; 9], None),
        ],
    );
    let mut random = Random(0x9e37_79b9_7f4a_7c15);
    for i in 0..6 {
        let edits = (0..60)
            .map(|j| {
                let key = random.key();
                let n = random.next(12);
                (key, (n > 2).then(|| vec![j as u8; n as usize]))
            })
            .collect();
        ordered(5 + i, edits);
    }
}

fn probes() {
    for n in [0_u8, 1, 2, 3, 4, 5, 6, 8, 9] {
        let mut rows = Rows::default();
        for j in 0..n {
            rows.apply(&[2 * j], None);
        }
        let mut expected = Vec::new();
        for q in 0..=2 * n {
            rows.work[2].set(0);
            let hit = rows.get(&[q]).is_some();
            expected.push(u8::try_from(rows.work[2].get()).unwrap());
            expected.push(hit as u8);
        }
        codecs::case("probes", n.into());
        println!(
            "\treturn sw_b_probes(n: {n}, expected: {})",
            literal(&expected)
        );
    }
}

use exact_store_api::{Batch, Operation};
include!(env!("ROW_SHAPE"));

// Keep several commits' first and last entries so adjacent runs cross.
// The full logs and all seeded histories run in the native comparison.
fn replay_inputs() {
    for (i, shape) in [Shape::Indexed, Shape::Strict].into_iter().enumerate() {
        let mut edits = Vec::new();
        for commit in 0..4 {
            let batch = Batch::new(shape.operations(commit)).unwrap();
            let entries = batch.entries().collect::<Vec<_>>();
            for (j, &(key, value)) in entries.iter().enumerate() {
                if j < 3 || j + 3 >= entries.len() {
                    edits.push((key.to_vec(), value.map(<[u8]>::to_vec)));
                }
            }
        }
        ordered(11 + i, edits);
    }
    let shape = Shape::Large;
    let batch = Batch::new(shape.operations(shape.full()[0])).unwrap();
    let (key, value) = batch.entries().next().unwrap();
    let value = value.unwrap();
    assert!(value.iter().all(|b| *b == value[0]));
    let mut rows = Rows::default();
    rows.apply(key, Some(value));
    codecs::case("large", 0);
    println!(
        "\treturn sw_b_large(key: {}, fill: {}, size: {}, capacity: {}, put_bytes: {})",
        literal(key),
        value[0],
        value.len(),
        rows.buffers[0].capacity(),
        rows.put_bytes
    );
}
