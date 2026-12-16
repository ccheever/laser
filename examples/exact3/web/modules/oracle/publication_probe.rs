// Compare the actual adapter with the map operations in the pinned Rust bodies.
// Digest and script bytes come directly from the shipping implementation.
#[allow(dead_code)]
#[path = "adapter/lib.rs"]
mod kw;
use exact_static_web::witness::canonical_artifact_digest as digest;
#[allow(unused_imports)]
use kw::observed;
use kw::{
    files::{flat, unflat, Files},
    publication as publish,
};
use sha2::{Digest, Sha256};

fn compare(i: usize, seed: u64) {
    let binary = &seed.to_le_bytes()[..(seed % 9) as usize];
    let slug = format!("p{seed:x}");
    let key = format!("カ/{slug}");
    let kind = (seed % 4) as u8;
    let name = match kind {
        0 => key.as_str(),
        1 => "exact-modules.mjs",
        2 => ".exact/auth/callback",
        _ => ".exact/auth/callback.js",
    };
    let mut expected = Files::from([("z".to_owned(), vec![]), ("α".to_owned(), vec![255])]);
    if seed & 8 != 0 {
        expected.insert(name.to_owned(), vec![0]);
    }
    let mut got = expected.clone();
    expected.insert(name.to_string(), binary.to_vec());
    publish::publish(&mut got, kind, &key, binary);
    assert_eq!(got, expected, "module {i} {seed:x}");

    let delta = Files::from([
        (key.clone(), seed.to_be_bytes().to_vec()),
        ("z".to_owned(), binary.to_vec()),
    ]);
    publish::apply(&mut got, &flat(&delta));
    expected.extend(delta);
    assert_eq!(got, expected, "world {i} {seed:x}");

    let code = format!("export default '{key}'");
    let api = format!("{{\"id\":{}}}", seed as u32);
    let asset = format!("{code}\nexport const __exact = {api};\n").into_bytes();
    let url = format!("exact-pkg/local/{slug}/{:x}.mjs", Sha256::digest(&asset));
    expected.insert(url.clone(), asset);
    assert_eq!(
        publish::local(&mut got, &slug, &code, &api),
        url,
        "local {i} {seed:x}"
    );
    assert_eq!(got, expected, "local {i} {seed:x}");

    let live = i % 3 != 1;
    let head = if i % 3 == 2 { "" } else { &key };
    if seed & 16 != 0 {
        got.insert("exact-preview.mjs".into(), vec![42]);
        expected.insert("exact-preview.mjs".into(), vec![42]);
    }
    if live && !head.is_empty() {
        expected.insert(
            "exact-preview.mjs".into(),
            include_bytes!(concat!(env!("RUST_TREE"), "/web/src/preview.js")).to_vec(),
        );
    }
    publish::preview(&mut got, head, live);
    assert_eq!(got, expected, "preview {i} {seed:x}");

    let late = i % 2 == 0;
    let missing = late && i % 4 == 2;
    let failed = i % 7 == 5;
    let names = [key.as_str(), "embed.mjs", "bridge.json"];
    let manifest = serde_json::json!({"files":names}).to_string().into_bytes();
    let mut reads = Files::from([(format!("{slug}/{key}"), binary.to_vec())]);
    let mut writes = Files::new();
    let mut url = String::new();
    let (table, ends) = kw::table(names.into_iter());
    let mut contents = binary.to_vec();
    let mut offsets = vec![contents.len() as u32];
    let mut status = vec![0];
    if !failed {
        let mut files = Files::from([
            (key.clone(), binary.to_vec()),
            ("bridge.json".into(), manifest.clone()),
        ]);
        reads.insert(format!("{slug}/bridge.json"), manifest.clone());
        if !missing {
            let js = code.into_bytes();
            contents.extend(&js);
            files.insert("embed.mjs".into(), js.clone());
            reads.insert(format!("{slug}/embed.mjs"), js);
        }
        status.extend([missing.into(), 0]);
        offsets.extend([contents.len() as u32; 2]);
        let address = (!missing).then(|| digest(&files));
        if late {
            let id = digest(&Files::from([(slug.clone(), manifest.clone())]));
            let marker = format!("worlds/ready/{id}.json");
            url = format!("/{marker}");
            writes.insert(marker, serde_json::to_vec(&address).unwrap());
        }
        if let Some(id) = address {
            for (name, bytes) in files {
                writes.insert(format!("worlds/{id}/{name}"), bytes);
            }
            url = format!("/worlds/{id}/embed.mjs");
        }
    }
    let (mut inputs, mut assets) = (Vec::new(), Vec::new());
    let result = publish::bundle(
        &slug,
        &manifest,
        &table,
        &ends,
        &contents,
        &offsets,
        &status,
        late,
        &mut inputs,
        &mut assets,
    );
    assert_eq!(result, url, "bundle {i} {seed:x}");
    assert_eq!(inputs, flat(&reads), "inputs {i} {seed:x}");
    assert_eq!(assets, flat(&writes), "assets {i} {seed:x}");
    assert_eq!(unflat(&assets), writes);
    // Cut the last record at a different point on each replay.
    let cut = inputs.len() - 1 - (seed as usize % binary.len().max(1));
    let mut dst = vec![0; inputs.len()];
    assert_eq!(
        kw::k::web_world_files(&inputs[..cut], &[], &mut dst).unwrap(),
        -3,
        "short {i} {seed:x}"
    );
}
fn main() {
    assert_eq!(kw::grow(0), 1);
    assert_eq!(kw::grow(0x7fffffff), 0xfffffffe);
    assert_eq!(kw::grow(0x80000000), u32::MAX as usize);
    assert_eq!(kw::grow(0xfffffffe), u32::MAX as usize);
    let count = std::env::args().nth(1).unwrap().parse::<usize>().unwrap();
    let mut seed = 1241u64;
    for i in 0..count {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        compare(i, seed);
    }
    println!("{count}");
}
