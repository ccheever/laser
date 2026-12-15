extern crate alloc;
use exact_core_plan::kept::{KeptEntry, KeptImage};
use exact_plan::{builder::PlanBuilder, Plan, TypeKind, Value};

mod ce_bindings { include!(env!("CE_BINDINGS")); }
mod ce_image {
    use crate::ce_bindings;
    include!("image_adapter.rs");
    include!("image_tables.rs");
}

fn verify(plan: &Plan, wire: &[u8], account: Option<&str>) -> bool {
    let stock = KeptImage::decode_for_account(plan, wire, account);
    let replay = ce_image::decode(plan, wire, account);
    assert_eq!(stock, replay, "account={account:?} bytes={wire:?}");
    if let Some(image) = &stock {
        assert_eq!(image.encode(), ce_image::encode(image));
    }
    stock.is_some()
}

fn entry(i: u8, value: Value) -> KeptEntry {
    KeptEntry {
        key: [i; 32],
        value,
        etag: Some(format!("  \u{2003}W/\"item-{i}\"\t")),
        last_modified: Some(" date ".to_owned()),
    }
}

fn main() {
    let mut builder = PlanBuilder::default();
    let number = builder.primitive(TypeKind::Number);
    let list = builder.list_with_maximum(number, std::num::NonZeroU32::new(1));
    let body = builder.record("Body", &[("xs", list)]);
    for (name, ty) in [("alpha", number), ("beta", number), ("delta", body), ("private", number)] {
        let source = builder.source(name, &[], ty);
        let headers: &[(&str, &str)] = if name == "private" {
            &[("auth", "Bearer {secret:token}"), ("lang", "fr")]
        } else {
            &[]
        };
        builder.fetch(source, "GET", "/data", "", &[], headers, "", "", "");
        let r = builder.resource(name, name, &[], ty, None);
        builder.set_resource_keep(r);
    }
    let p = builder.plan();
    let mut cases = 0;
    let mut valid = 0;
    let mut check = |wire: &[u8], key: Option<&str>| {
        let yes = verify(p, wire, key);
        cases += 1;
        valid += yes as u32;
        yes
    };
    let mut frames = Vec::new();
    for key in [None, Some("β")] {
        let mut img = KeptImage { account_key: key.map(str::to_owned), ..Default::default() };
        let empty = img.encode();
        assert!(check(&empty, key));
        let mut legacy = empty.clone();
        legacy[4] -= 2;
        assert!(check(&legacy, key));
        for (i, name) in ["alpha", "beta"].into_iter().enumerate() {
            img.entries.insert(name.to_owned(), entry(i as u8, Value::Number(12.5)));
        }
        let wire = img.encode();
        assert!(check(&wire, key));
        for at in 0..wire.len() {
            assert!(!check(&wire[..at], key));
        }
        for other in [None, Some(""), Some("β"), Some("a")] {
            assert_eq!(check(&wire, other), other == key);
        }
        // Keep two entries and repeat the original entry verbatim.
        let mut duplicate = empty.clone();
        let count = empty.len()-2;
        duplicate[count] = 2;
        let mut one = img.clone();
        one.entries.remove("beta");
        let bytes = one.encode();
        for _ in 0..2 { duplicate.extend_from_slice(&bytes[empty.len()..]); }
        assert!(!check(&duplicate, key));
        for value in ["", " ", "bad\nline", &"x".repeat(512), &"x".repeat(513)] {
            one.entries.get_mut("alpha").unwrap().etag = Some(value.to_owned());
            check(&one.encode(), key);
        }
        let mut private = img.clone();
        private.entries.insert("private".to_owned(), entry(4, Value::Number(3.0)));
        assert_eq!(check(&private.encode(), key), key.is_some());
        frames.push((key, private.encode()));
        for xs in [vec![], vec![Value::Number(2.)], vec![Value::Bool(true)],
                   vec![Value::Number(2.), Value::Number(3.)]] {
            let item = Value::record(vec![Value::list(xs)]);
            img.entries.insert("delta".to_owned(), entry(5, item));
            let row = img.encode();
            check(&row, key);
            frames.push((key, row));
        }
    }
    for n in [524287, 524288, 524289] { assert!(!check(&vec![0; n], None)); }
    let mut seed = 0xce1a9e31u32;
    let mut draw = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize
    };
    for _ in 0..1_000_000 {
        let (key, original) = &frames[draw() % frames.len()];
        let mut wire = original.clone();
        let at = draw() % wire.len();
        match draw() % 6 {
            0 => wire.truncate(at),
            1 => wire.push(draw() as u8),
            2 => wire[at] ^= 1 << (draw() % 8),
            3 => { wire.remove(at); }
            4 => wire[at] = draw() as u8,
            _ => wire[at..].fill(255),
        }
        check(&wire, *key);
    }
    for len in [0, 1, 65535, 65536] {
        let header = KeptImage {
            account_key: Some("a".repeat(len)),
            ..Default::default()
        };
        assert_eq!(header.encode(), ce_image::encode(&header));
        for field in 0..3 {
            let mut item = KeptImage::default();
            let mut row = entry(0, Value::Bool(false));
            let mut name = "item".to_owned();
            let long = "x".repeat(len);
            match field {
                0 => name = long,
                1 => row.etag = Some(long),
                _ => row.last_modified = Some(long),
            }
            item.entries.insert(name, row);
            assert_eq!(item.encode(), ce_image::encode(&item));
        }
    }
    for len in [262138, 262139, 262140, 524288] {
        let mut item = KeptImage::default();
        for name in ["alpha", "beta"] {
            item.entries.insert(name.into(), entry(0, Value::str(&"x".repeat(len))));
        }
        item.entries.insert("last".into(), entry(1, Value::Bool(true)));
        assert_eq!(item.encode(), ce_image::encode(&item));
    }
    // Two entries fill the image. A later one leaves the complete
    // prefix intact, without treating its end as an invalid cursor.
    let mut full = KeptImage::default();
    for (name, len) in [("a", 262139), ("b", 262045), ("c", 1)] {
        let row = KeptEntry {
            key: [0; 32],
            etag: None,
            last_modified: None,
            value: Value::str(&"x".repeat(len)),
        };
        full.entries.insert(name.into(), row);
    }
    let stock = full.encode();
    assert_eq!(stock.len(), 524288);
    assert_eq!(stock[6..8], [2, 0]);
    assert_eq!(stock, ce_image::encode(&full));
    println!("{cases} {valid}");
}
