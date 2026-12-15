use super::*;
use exact_game_asset::{
    catalogue::{write, Cells, Entry, Place},
    record::Sampling,
    Facts, Kind, START,
};
use exact_game_web::core::{Component, Game, Identity, Input, Registration, World};
use std::fmt::Write;
struct Sample;
impl Game for Sample {
    type Args = ();
    fn registration() -> Registration {
        Registration::new().list(exact_game_2d::list())
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
impl WebGame for Sample {
    fn producers(_: &mut Renderer) {}
    fn identity() -> Identity {
        Identity::default()
    }
}
impl Pictured for Sample {
    fn pictures(_: &mut Renderer, _: &Shelf) {}
}
mod exported {
    use super::Sample;
    crate::export!(Sample);
}
#[test]
fn harvest() {
    let mut v = String::new();
    let mut seed = 83427u64;
    for n in [0, 1, 2, 9] {
        let mut s = Session::new(1, 0);
        s.bytes = vec![0; 8];
        assert_eq!(s.make::<Sample>(), 0, "{}", s.message);
        let mut rows = Vec::new();
        for i in 0..n {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            rows.push(Entry {
                handle: i + 1,
                digest: seed,
                group: START,
                bytes: 128,
                kind: Kind::Picture,
                place: Place::Nearest,
                sampling: Sampling::Nearest,
                border: 0,
                layer: u32::try_from(i).unwrap(),
                origin: [0, 0],
                size: [1, 1],
                cells: Cells::Grid([1, 1]),
                keepers: 0,
            });
        }
        s.bytes = write(64, [u32::try_from(n).unwrap(), 0], &rows, &[]);
        s.output = vec![222; 80];
        assert_eq!(shelve::<Sample>(&mut s), 0, "{}", s.message);
        assert!(s.bytes.is_empty());
        // The seed this build's flags leave on the session after shelving.
        let seeded = match s.shared().seed {
            None => 0,
            Some(exact_game_web::Seed::DigestUnchecked) => 1,
            Some(exact_game_web::Seed::RebuildLeavesGateOpen) => 2,
            Some(_) => 3,
        };
        writeln!(v,"pub fn test_wp_wanted{n}() -> bool:\n\tvar ids: FixedArray[u64, 9]=fixed_new()\n\tvar dst: FixedArray[u8, 73]=fixed_new()").unwrap();
        writeln!(v,"\tif wp_seed(unchecked: {}, rebuild: {})!={seeded}: return false",cfg!(web_seed_digest_unchecked),cfg!(web_seed_rebuild_gate_open)).unwrap();
        for (i, row) in rows.iter().enumerate() {
            writeln!(v, "\tids[{i}]={}", row.digest).unwrap();
        }
        writeln!(v,"\tif wp_size({n})!={}: return false\n\tif not wp_write(wanted: ids.as_slice().take({n}), edit dst: dst.as_mut_slice()): return false",s.output.len()).unwrap();
        writeln!(v,"\tif not wp_write(wanted: ids.as_slice().take({n}), edit dst: dst.as_mut_slice().take_mut({})): return false",s.output.len()).unwrap();
        for (i, b) in s.output.iter().enumerate() {
            writeln!(v, "\tif dst[{i}]!={b}: return false").unwrap();
        }
        let ready = s.shared().arrived();
        let arrived = exported::arrived(&mut s);
        writeln!(v, "\treturn wp_arrived({ready})=={arrived}").unwrap();
        // The upload's encoded bytes, which `wp_live` selects the form of.
        // The adapter's harvest must reproduce them byte for byte.
        assert_eq!(upload(&mut s), 0, "{}", s.message);
        let encoded: String = s.output.iter().map(|b| format!("{b:02x}")).collect();
        writeln!(v,"pub fn test_wp_upload{n}() -> bool:\n\t// upload encodes {} bytes in the recorded form: {encoded}\n\treturn not wp_live()",s.output.len()).unwrap();
        assert_eq!(absent(&mut s), 1);
        assert_eq!(bound(&mut s, 1024), 0);
        s.bytes = vec![7; 3];
        assert_eq!(record(&mut s, seed), u32::from(n != 0));
        assert!(s.bytes.is_empty());
    }
    let mut s = Session::new(1, 0);
    for op in 1..=5 {
        s.bytes = vec![4, 3, 2, 1];
        let rc = match op {
            1 => shelve::<Sample>(&mut s),
            2 => record(&mut s, 1),
            3 => absent(&mut s),
            4 => upload(&mut s),
            _ => bound(&mut s, 1),
        };
        assert_eq!(rc, 1);
        let first = if s.bytes.is_empty() { 9 + op } else { op };
        writeln!(v,"pub fn test_wp_call{op}() -> bool:\n\treturn wp_start({op})=={first} and wp_next(cmd: {op}, ok: false)==0").unwrap();
    }
    // The exported calls themselves, as the crate's `export!` defines them.
    let mut e = Session::new(1, 0);
    e.bytes = vec![0; 8];
    assert_eq!(e.make::<Sample>(), 0, "{}", e.message);
    let facts = exported::pictures_facts(&mut e);
    let arrived = exported::arrived(&mut e);
    let ready = e.shared().arrived();
    writeln!(
        v,
        "pub fn test_wp_identity() -> bool:\n\treturn wp_facts({0})=={facts} and wp_arrived(true)==1 and wp_arrived({ready})=={arrived}",
        Facts::ID
    )
    .unwrap();
    for (cmd, next) in [
        (10, 1),
        (11, 2),
        (1, 6),
        (6, 7),
        (7, 0),
        (2, 0),
        (3, 8),
        (4, 9),
        (5, 0),
        (8, 0),
        (9, 0),
    ] {
        writeln!(v,"pub fn test_wp_order{cmd}() -> bool:\n\treturn wp_next(cmd: {cmd}, ok: true)=={next} and wp_next(cmd: {cmd}, ok: false)==0").unwrap();
    }
    v.push_str("pub fn test_wp_policy() -> bool:\n\treturn not wp_live() and wp_seed(unchecked: true, rebuild: true)==2 and wp_seed(unchecked: true, rebuild: false)==1 and wp_seed(unchecked: false, rebuild: false)==0\npub fn test_wp_short() -> bool:\n\tvar ids: FixedArray[u64, 1]=fixed_new()\n\tvar dst: FixedArray[u8, 7]=fixed_new()\n\tdst[0]=99\n\tif wp_write(wanted: ids.as_slice(), edit dst: dst.as_mut_slice()): return false\n\treturn dst[0]==99\n");
    v.push_str("pub fn test_wp_unknown() -> bool:\n\treturn wp_start(0)==0 and wp_start(6)==0 and wp_start(4294967295)==0\n");
    v.push_str(include_str!("bounds.lsrk"));
    std::fs::write(std::env::var("VECTORS").unwrap(), v).unwrap();
}
