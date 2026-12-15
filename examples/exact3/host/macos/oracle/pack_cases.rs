// The pinned prebuilt::Record definition (including derive attributes)
// is included from the stock source by the harness, never used as a K input.
use serde::{Deserialize, Serialize};
include!("stock_record.rs");

fn pack_case(i: usize, r: usize, q: &str, value: &str) -> bool {
    let format = ["0", "1", "255", "256", "4294967296", "-1", "-0", "1.0", "1e0", value][(r >> 11) % 10];
    let mut packet = match i % 14 {
        0 => format!(r#"{{"format":1,"builder":{q},"recipe":"r","archive":"a"}}"#),
        1 => format!(r#"{{"archive":"a","recipe":"r","builder":{q},"\u0066ormat":{format}}}"#),
        2 => format!(r#"{{"format":1,"builder":{q},"recipe":"r","archive":"a","extra":{value}}}"#),
        3 => format!(r#"{{"format":1,"builder":{q},"recipe":"r","archiv\u0065":"a","archive":{q}}}"#),
        4 => format!(r#"{{"format":1,"builder":{q},"recipe":{value}}}"#),
        5 => format!(r#"[1,{q},"r","a",0]"#),
        6 => format!(r#"[1,{q},"r"]"#),
        7 => format!(r#"[{format},"r",{q},"a"]"#),
        8 => format!(r#"[1,"b","\\\n",{q}] "#),
        9 => format!(r#"{{"archive":{value},"format":1,"builder":{q},"recipe":"r"}}"#),
        10 => format!(r#"{{"format":1,"builder":{q},"recipe":"r","archive":"a"}}x"#),
        11 => format!(r#"[1,{q},{q},{q}]"#),
        12 => format!(r#"[1,{q},"r","a"]"#),
        _ => value.to_owned(),
    }.into_bytes();
    if i % 14 == 12 {
        let at = (r >> 4) % packet.len();
        packet[at] = (i / 14) as u8;
    }
    let stock = serde_json::from_slice::<Record>(&packet);
    let mut data = vec![0; packet.len()];
    let mut slots = [0; 7];
    let status = k::mac_pack_decode(&packet, &mut slots, &mut data).unwrap();
    assert_eq!(status, u32::from(stock.is_ok()), "pack {i}: {packet:?}");
    let Ok(record) = stock else { return false };
    assert_eq!(slots[0], u32::from(record.format), "pack {i}: {packet:?}");
    let part = |j: usize| {
        let start = slots[j] as usize;
        &data[start..start + slots[j + 1] as usize]
    };
    assert_eq!((part(1), part(3), part(5)),
        (record.builder.as_bytes(), record.recipe.as_bytes(), record.archive.as_bytes()), "pack {i}: {packet:?}");
    let mut candidate = Record {format: 1, builder: record.builder.clone(),
        recipe: record.recipe.clone(), archive: record.archive.clone()};
    match (r >> 9) % 4 {
        1 => candidate.builder.push('a'),
        2 => candidate.recipe.push('a'),
        3 => candidate.archive.push('a'),
        _ => {}
    }
    let same = k::mac_pack_matches(&slots, &data, candidate.builder.as_bytes(),
        candidate.recipe.as_bytes(), candidate.archive.as_bytes()).unwrap();
    assert_eq!(same, record == candidate, "pack comparison {i}: {packet:?}");
    true
}
