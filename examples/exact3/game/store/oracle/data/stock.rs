//! Transport the original store's values into the shared-module replay.
use exact_game_data::{Data, DecodeError, Reader, Writer};
use exact_game_data::refusal::{Argument, Fragment};
use exact_game_store::Entity;

fn hex(b: &[u8]) -> String {
    b.iter().map(|n| format!("{n:02x}")).collect()
}

fn main() {
    let shape = Entity::shape();
    let mut w = Writer::new();
    shape.encode(&mut w);
    println!("shape {}", hex(w.as_bytes()));
    for tag in [0, 1, 2, u32::MAX] {
        println!("path {tag} {}", hex(shape.path_names(&[tag]).as_bytes()));
    }
    for value in [0, 1, 2, 3, 4, 255, 65536, u32::MAX] {
        let mut out = Writer::new();
        out.u32(value);
        out.raw(&[6, 7, 8]);
        for n in 0..=7 {
            for count in [false, true] {
                let src = &out.as_bytes()[..n];
                let mut r = Reader::new(src);
                let got = if count { r.count().map(|x| x as u32) } else { r.u32() };
                let (word, code, at) = match got {
                    Ok(x) => (x, 0, 0),
                    Err(DecodeError::End { at }) => (0, 1, at),
                    Err(DecodeError::Invalid { at, what: "a count within the bytes" }) => (0, 2, at),
                    other => panic!("{other:?}"),
                };
                println!("read {value} {n} {} {word} {code} {at} {}", count as u32, r.position());
            }
        }
        println!("write {value} {}", hex(&out.as_bytes()[..4]));
    }
    let mut scratch = exact_game_data::SortScratch::default();
    for n in [0, 1, 2, 5, 6, 17, 32, 9, 3] {
        let mut entries: Vec<u32> = (0..n).collect();
        exact_game_data::shared_sort_by_with(&mut entries, &mut scratch, |a, b|
            ((a * 7 + 3) % 5).cmp(&((b * 7 + 3) % 5)));
        println!("order {n} {}", hex(&entries.iter().map(|x| *x as u8).collect::<Vec<_>>()));
    }
    let f = Fragment::new("position → fallback".into(), "E0487", vec![
        Argument::Unsigned(42), Argument::Text("Position"), Argument::Unsigned(98),
        Argument::Text("Base"), Argument::Unsigned(4), Argument::Unsigned(9)]);
    let mut receipt = Vec::new();
    f.data.write::<()>(|part| { receipt.extend_from_slice(part); Ok(()) }).unwrap();
    println!("notice {} {}", hex(f.to_string().as_bytes()), hex(&receipt));
}
