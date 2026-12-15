use super::*;
use exact_secrets::desktop::JournaledFileFallback;
use std::fs;

pub fn emit() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("slots");
    let fb = JournaledFileFallback::open(dir.clone()).unwrap();
    let mut prior = String::new();
    for (i, (key, value)) in [
        ("z", Some("v1")),
        ("k", Some("v2")),
        ("a", Some("é😀\n\t\0\u{b}")),
        ("z", Some("a\"\\b")),
        ("k", None),
        ("no", None),
        ("a", Some("")),
    ]
    .into_iter()
    .enumerate()
    {
        fb.write(key, value).unwrap();
        let seq = i + 1;
        let slot = fs::read_to_string(dir.join(format!("secrets.slot{}.json", seq % 2))).unwrap();
        let journal = fs::read_to_string(dir.join("fallback.journal.jsonl")).unwrap();
        let event = journal.split_inclusive('\n').last().unwrap();
        println!(
            "pub fn test_sec_codec_{i}() -> bool:\n\tfacets no_gc, fuel
	var buf: FixedArray[u8,512]=fixed_new()
	var tape: FixedArray[u32,512]=fixed_new()
	var dst: FixedArray[u8,4096]=fixed_new()
	var res: FixedArray[u64,2]=fixed_new()"
        );
        let args="edit buf: buf.as_mut_slice(),edit tape: tape.as_mut_slice(),edit dst: dst.as_mut_slice(),edit result: res.as_mut_slice()";
        let op = if value.is_some() { 2 } else { 3 };
        println!(
            "\tif sec_slot(s: {},key: {},value: {},op: {op},{args})!=0: return false",
            bytes(&prior),
            bytes(key),
            bytes(value.unwrap_or(""))
        );
        println!("\tif res[0]!={seq} or res[1]!={}: return false", slot.len());
        println!(
            "\tif not gr_eq(a: dst.as_slice().take({}),b: {}): return false",
            slot.len(),
            bytes(&slot)
        );
        let got = fb.read(key).unwrap();
        println!(
            "\tif sec_slot(s: {},key: {},value: b\"\",op: 1,{args})!={}: return false",
            bytes(&slot),
            bytes(key),
            if got.is_none() { 2 } else { 0 }
        );
        if let Some(ref v) = got {
            println!(
                "\tif res[1]!={} or not gr_eq(a: dst.as_slice().take({}),b: {}): return false",
                v.len(),
                v.len(),
                bytes(v)
            );
        }
        println!("\tif sec_journal(key: {},seq: {seq},present: {},edit dst: dst.as_mut_slice())!={}: return false",bytes(key),value.is_some(),event.len());
        println!(
            "\treturn gr_eq(a: dst.as_slice().take({}),b: {})",
            event.len(),
            bytes(event)
        );
        prior = slot;
    }
    fs::remove_file(dir.join("secrets.slot0.json")).unwrap();
    let path = dir.join("secrets.slot1.json");
    for (i, s) in [
        prior.replace("\"seq\":7", "\"seq\":6"),
        prior.replace("\"a\":\"\"", "\"a\":\"wrong\""),
        "{torn-json".to_owned(),
        prior.replace("\"seq\":7", "\"seq\":07"),
        prior.replace("\"a\":\"\"", "\"\\u0061\":\"\""),
    ]
    .into_iter()
    .enumerate()
    {
        fs::write(&path, &s).unwrap();
        let status = match fb.read("a") {
            Ok(Some(_)) => 0,
            Err(SecretStoreError::Corrupted { .. }) => 1,
            _ => panic!(),
        };
        println!("pub fn test_sec_damage_{i}() -> bool:\n\tfacets no_gc, fuel
	var buf: FixedArray[u8,512]=fixed_new()
	var tape: FixedArray[u32,512]=fixed_new()
	var dst: FixedArray[u8,4096]=fixed_new()
	var res: FixedArray[u64,2]=fixed_new()
	return sec_slot(s: {},key: b\"\",value: b\"\",op: 0,edit buf: buf.as_mut_slice(),edit tape: tape.as_mut_slice(),edit dst: dst.as_mut_slice(),edit result: res.as_mut_slice())=={status}",bytes(s));
    }
}
