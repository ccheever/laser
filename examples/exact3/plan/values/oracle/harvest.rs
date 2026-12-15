use exact_plan::{
    page::{Page, FIELDS, GPU_TIERS, NAVIGATION_TYPES, SOURCE},
    Value,
};
use std::fs::write;

fn main() {
    let mut data = Vec::new();
    let mut seed = 9876u32;
    for bits in (0..32)
        .map(|i| 1u32 << i)
        .chain([0, u32::MAX])
        .chain((0..256).map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed
        }))
    {
        let p = Page::from_bits(bits);
        data.extend(bits.to_le_bytes());
        data.extend(p.bits().to_le_bytes());
        data.push(p.in_background() as u8);
        for x in [
            p.hidden as u32,
            p.background.map_or(0, |x| x as u32 + 1),
            p.on_line as u32,
            p.can_share as u32,
            p.can_share_files as u32,
            p.can_share_pictures as u32,
            p.can_open_files as u32,
            p.iframe_partition as u32,
            p.has_focus as u32,
            p.navigation as u32,
            p.frozen as u32,
            p.persisted as u32,
            p.restores as u32,
            p.gpu_tier as u32,
        ] {
            data.extend(x.to_le_bytes());
        }
        let name = FIELDS[(bits as usize) % FIELDS.len()];
        for (q, n) in [(0, name), (0, "bogus"), (1, ""), (2, ""), (3, "")] {
            data.push(q);
            data.push(u8::try_from(n.len()).unwrap());
            data.extend(n.as_bytes());
            let v = match q {
                0 => p.field(n),
                1 => Some(Value::str(p.gpu_tier())),
                2 => Some(Value::str(p.navigation_type())),
                _ => Some(Value::str(p.visibility_state())),
            };
            let code = match &v {
                None => u32::MAX,
                Some(Value::Bool(b)) => 16 + *b as u32,
                Some(Value::Number(n)) => 32 + *n as u32,
                Some(v) => u32::try_from(v.text_len()).unwrap(),
            };
            data.extend(code.to_le_bytes());
            if let Some(v) = v {
                data.extend(v.text().as_bytes());
            }
        }
    }
    write("page.bin", data).unwrap();
    let mut names = Vec::new();
    for table in [&[SOURCE][..], FIELDS, &GPU_TIERS, &NAVIGATION_TYPES] {
        let mut bytes = table.join("\0");
        if table.len() != 1 {
            bytes.push('\0');
        }
        names.extend(u32::try_from(bytes.len()).unwrap().to_le_bytes());
        names.extend(bytes.as_bytes());
    }
    write("names.bin", names).unwrap();
}
