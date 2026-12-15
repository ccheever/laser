#![allow(dead_code)]
include!(concat!(env!("RUST_TREE"), "/android/shell/src/input.rs"));

pub fn emit() {
    use Phase::*;
    let mut inputs = Inputs::default();
    inputs.focused = true;
    println!("pub fn test_ash_contacts() -> bool:\n\tvar t: FixedArray[i32, 193]=fixed_new()");
    for (device, scan_code, code, phase, repeat_count) in [
        (1, 4, 4, Down, 0),
        (1, 4, 4, Down, 1),
        (1, 4, 9, Down, 0),
        (1, 0, 4, Down, 0),
        (1, 0, 9, Down, -1),
        (2, 4, 4, Down, 0),
        (1, 4, 9, Up, 0),
        (1, 4, 4, Up, 0),
        (1, 0, 4, Cancel, 0),
        (1, 0, 9, Move, 0),
        (2, 4, 4, Down, 0),
        (2, 4, 4, Up, 0),
        (-1, -4, -5, Down, 1),
        (-1, -4, -5, Down, 0),
        (-1, -4, -5, Cancel, 1),
        (1, 0, 9, Up, 0),
    ] {
        let sample = KeySample {
            phase,
            device,
            code,
            scan_code,
            repeat_count,
            at_ns: 2,
        };
        let spare = inputs.spare();
        let action = match inputs.post_key(sample) {
            Posted::Queued if phase == Down => 1,
            Posted::Queued => 2,
            Posted::Repeat => 3,
            Posted::Refused => 0,
            Posted::CanceledPrevious => unreachable!(),
        };
        println!("\tif ash_press(edit t: t.as_mut_slice(), device: {device}, scan: {scan_code}, code: {code}, phase: {}, repeats: {repeat_count}, spare: {spare})!={action} or t[0]!={}: return false",phase as u32,inputs.keys.len());
        println!("\tif ash_held(t: t.as_slice(), device: {device}, scan: {scan_code}, code: {code}, focused: true)!={}: return false",inputs.holds_key(sample));
    }
    println!("\treturn true");
    let mut tokens = BTreeMap::new();
    println!("pub fn test_ash_tokens() -> bool:\n\tvar table: FixedArray[i64, 8]=fixed_new()");
    for (key, remove) in [
        (1, false),
        (2, false),
        (3, false),
        (4, false),
        (-1, false),
        (0, false),
        (2, false),
        (4, true),
        (-1, true),
        (9, true),
        (0, true),
        (2, true),
        (1, true),
        (3, true),
        (i64::MAX, false),
        (i64::MIN, false),
        (0x01000000000000ff, false),
        (-257, false),
    ] {
        let n = tokens.len();
        let pos = tokens.range(..key).count() * 2 + tokens.contains_key(&key) as usize;
        if remove {
            tokens.remove(&key);
        } else {
            tokens.insert(key, ());
        }
        let bits = key as u64;
        println!("\tif ash_index(edit tokens: table.as_mut_slice(), count: {n}, token: ash_signed_token(0x{bits:016x}), remove: {remove})!={pos}: return false");
        for (i, v) in tokens.keys().enumerate() {
            println!("\tif as_u64(table[{i}])!=0x{:016x}: return false", *v as u64);
        }
    }
    println!("\treturn true");
}
