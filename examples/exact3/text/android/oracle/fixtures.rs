use exact_text_android::{HostShapedRun, Utf16Map};

fn wire(raw: &[u8]) -> Option<HostShapedRun> {
    let result = exact_text_android::decode_packed_run(raw);
    let mut output = vec![];
    if let Some(run) = &result {
        output.push(run.total_advance.to_bits());
        for g in &run.glyphs {
            output.extend([
                g.id,
                g.advance.to_bits(),
                g.x_offset.to_bits(),
                g.y_offset.to_bits(),
                g.utf16_index,
                g.face_key.len() as u32,
            ]);
            output.extend(g.face_key.bytes().map(u32::from));
        }
    }
    let mut end = raw.len();
    while end > 0 && raw[end - 1] == 0 {
        end -= 1;
    }
    println!("[0,{}, {:?}, {:?}]", raw.len(), &raw[..end], output);
    result
}

fn map(s: &str) {
    let mut m = Utf16Map::default();
    m.fill(s);
    let mut result = vec![m.unit_len()];
    result.extend((0..=s.len() + 1).map(|i| m.unit(i)));
    result.extend((0..=m.unit_len() + 1).map(|i| m.byte(i)));
    println!("[1,0,{:?},{:?}]", s.as_bytes(), result);
}

include!("trace.rs");
include!("extra.rs");
mod cases {
    include!(env!("CASES"));
}
fn main() {
    cases::all();
    exchanged_fonts();
    extra();
    audit_cases();
    for s in ["", "a", "🌍", "éह🌍Z", "\u{ffff}\u{10000}", "a\0b"] {
        map(s)
    }
    wire(&[0, 0, 0, 0, 2, 0, 0, 0, 2, 0, 65, 66]);
    let mut raw = vec![0; 12];
    wire(&raw);
    raw[4] = 1;
    raw[8] = 1;
    raw[10] = b'q';
    raw.truncate(11);
    raw.extend(1u32.to_le_bytes());
    raw.extend(23u32.to_le_bytes());
    raw.extend(0u16.to_le_bytes());
    for v in [0x7fa01234u32, 0x80000000, 0xffffffff, 0xffffffff] {
        raw.extend(v.to_le_bytes());
    }
    for n in 0..=raw.len() {
        wire(&raw[..n]);
    }
    raw.extend([66, 77]);
    wire(&raw);
    raw[19] = 1;
    wire(&raw);
    raw[19] = 0;
    for c in [0x80, 0xc2, 0xff] {
        raw[10] = c;
        wire(&raw);
    }
    raw[10] = b'f';
    for i in 0..raw.len() {
        raw[i] ^= 0x80;
        wire(&raw);
        raw[i] ^= 0x80;
    }
}
