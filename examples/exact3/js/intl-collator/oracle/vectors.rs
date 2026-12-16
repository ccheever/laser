use exact_js_intl_collator::*;
fn main() {
    more();
    println!("\n@export_abi\npub fn test_jc_magic() -> bool:\n\tfacets no_gc, fuel");
    let mut blobs = vec![
        b"NOT_ICU".to_vec(),
        vec![],
        b"EXICU02\0".to_vec(),
        b"EXICU02\0\0\0".to_vec(),
    ];
    for i in 0..8 {
        let mut b = b"EXICU02\0\0\0".to_vec();
        b[i] ^= 1;
        blobs.push(b);
    }
    for b in blobs {
        let error = CollatorCatalogue::from_postcard(&b).err();
        let valid = error.as_deref() != Some("invalid icu.postcard magic header");
        let text: String = b.iter().map(|c| format!("\\x{c:02x}")).collect();
        println!("\tif jc_header(b\"{text}\")!={valid}: return false");
    }
    println!("\treturn true");
}
fn bytes(s: &str) -> String {
    format!(
        "b\"{}\"",
        s.bytes().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn more() {
    let blob = exact_js_intl_pack::pack_collator(None).unwrap();
    let mut c = CollatorCatalogue::from_postcard(&blob).unwrap();
    use CollatorSensitivity::*;
    for (i, (tag, a, b, s, numeric)) in [
        ("en-US", "a", "b", Variant, false),
        ("en-US-x-a", "a2", "a10", Base, true),
        ("en-US", "item2", "item10", Variant, true),
        ("sv", "ö", "z", Variant, false),
        ("en-US", "ö", "z", Variant, false),
        ("en-US", "A", "a", Case, false),
        ("en-u-kf-upper", "A", "a", Case, false),
        ("en-u-kn-true", "item2", "item10", Base, false),
        ("en-u-kn-false", "item2", "item10", Base, false),
        ("en-u-ca-gregory-kn", "item2", "item10", Base, false),
        ("en-u-kn-true-kn-false", "item2", "item10", Base, false),
        ("en-1901-1901", "a", "a", Case, false),
        ("en-t-k0", "a", "a", Case, false),
        ("en", "é", "e", Accent, false),
        ("en", "é", "e", Base, false),
        ("en", "e\u{301}", "é", Variant, false),
        ("en-u-kn", "item2", "item10", Variant, false),
        ("en", "a", "", Base, false),
        ("en", "a2", "a10", Variant, false),
        ("", "a", "b", Variant, false),
        ("en--GB", "a", "b", Base, false),
        ("en-u", "a", "b", Base, false),
        ("co-b-true-İ", "a", "b", Variant, false),
        ("en-b-ab-İ", "a", "b", Variant, false),
        ("JJK-a-İ-Z3l9RaXi", "a", "b", Variant, false),
        ("vG-j-J4dnx-st_ECY0-e69-kf", "a", "b", Variant, false),
        ("en-a-İ", "a", "b", Variant, false),
        ("en-a-é", "a", "b", Variant, false),
        ("en-x-İ", "a", "b", Variant, false),
        ("en-u-İ", "a", "b", Variant, false),
        ("en-t-İ", "a", "b", Variant, false),
        ("fr-CA-s-İ", "a", "b", Variant, false),
        ("en-a-bc_de", "a", "b", Variant, false),
        ("en_US", "a", "b", Variant, false),
        ("en-a-bc", "a", "b", Variant, false),
        ("en-a-ab-_-cd", "a", "b", Variant, false),
        ("en-a-ab-________", "a", "b", Variant, false),
        ("en-a-ab-_________", "a", "b", Variant, false),
        ("en-a-ab-", "a", "b", Variant, false),
        ("en-a-İ-u-kn", "a", "b", Variant, false),
        ("en-0-İ-abc-u-kn", "a", "b", Variant, false),
        ("en-a-ı-ok-K", "a", "b", Variant, false),
        ("en-a-_-ab", "a", "b", Variant, false),
        ("en-a--ab", "a", "b", Variant, false),
        ("en-t-aa-İ-abc", "a", "b", Variant, false),
        ("en-u-abc-İ", "a", "b", Variant, false),
        ("en-x-aa-İ", "a", "b", Variant, false),
        ("en-b-İ-İ", "a", "b", Variant, false),
        ("en-3-jM-s-h4", "a", "b", Variant, false),
        ("en-5-ab-u-kn", "a", "b", Variant, false),
        ("en-u-kn-5-ab", "a", "b", Variant, false),
        ("en-8-ab-x-cd", "a", "b", Variant, false),
        ("en-0-ab-p-cd", "a", "b", Variant, false),
        ("es-8-99qg-x-5V-2r5c", "a", "b", Variant, false),
        ("en-3-ab-r-cd", "a", "b", Variant, false),
        ("en-3-ab-t-cd", "a", "b", Variant, false),
        ("en-a-ab-b-cd", "a", "b", Variant, false),
        ("zh-9-2Qg-Y", "a", "b", Variant, false),
        ("en-3-jM-3-h4", "a", "b", Variant, false),
        ("en-s-ab-S-cd", "a", "b", Variant, false),
        ("en-0-ab-0-cd", "a", "b", Variant, false),
        ("en-z-ab-Z-cd", "a", "b", Variant, false),
        ("en-u-kn-U-ca", "a", "b", Variant, false),
        ("en-x-8-ab-x", "a", "b", Variant, false),
        ("en-9-ab-z-cd", "a", "b", Variant, false),
        ("en-9-ab-a-cd", "a", "b", Variant, false),
        ("en-0-aa-z-zz", "a", "b", Variant, false),
        ("en-0-ab-P-cd", "a", "b", Variant, false),
        ("en-p-cd-0-ab", "a", "b", Variant, false),
        ("en-1-ab-Q-cd", "a", "b", Variant, false),
        ("en-q-cd-1-ab", "a", "b", Variant, false),
        ("en-2-ab-R-cd", "a", "b", Variant, false),
        ("en-r-cd-2-ab", "a", "b", Variant, false),
        ("en-3-ab-S-cd", "a", "b", Variant, false),
        ("en-s-cd-3-ab", "a", "b", Variant, false),
        ("en-4-ab-T-en", "a", "b", Variant, false),
        ("en-t-en-4-ab", "a", "b", Variant, false),
        ("en-5-ab-U-kn", "a", "b", Variant, false),
        ("en-u-kn-5-ab", "a", "b", Variant, false),
        ("en-6-ab-V-cd", "a", "b", Variant, false),
        ("en-v-cd-6-ab", "a", "b", Variant, false),
        ("en-7-ab-W-cd", "a", "b", Variant, false),
        ("en-w-cd-7-ab", "a", "b", Variant, false),
        ("en-8-ab-X-cd", "a", "b", Variant, false),
        ("en-x-cd-8-ab", "a", "b", Variant, false),
        ("en-9-ab-Y-cd", "a", "b", Variant, false),
        ("en-y-cd-9-ab", "a", "b", Variant, false),
    ]
    .into_iter()
    .enumerate()
    {
        let x = c.compare(
            tag,
            &CollatorOptions {
                sensitivity: s,
                numeric,
            },
            a,
            b,
        );
        let code = match x {
            Ok(y) => y as i32 + 2,
            Err(e) if e.ends_with("invalid") => 11,
            Err(e) if e.ends_with("subtag") => 12,
            Err(e) if e.ends_with("Duplicated extension") => 14,
            Err(e) if e.ends_with("extension") => 13,
            _ => panic!(),
        };
        println!("\n@export_abi\npub fn test_jc_order_{i}() -> bool:\n\tfacets no_gc, fuel\n\tif jc_test_pair(tag: {}, a: {}, other: {}, option: {})!={code}: return false\n\treturn true",bytes(tag),bytes(a),bytes(b),s as u32+4*numeric as u32);
    }
    let opts = CollatorOptions::default();
    for (i, marker) in [
        0x1b97d363u32,
        0xee2aab00,
        0x96bbc16b,
        0xc26da1f2,
        0x232d47c9,
        0x6819b266,
        0x011ad855,
        0x77f84ee8,
        0xbe508063,
    ]
    .into_iter()
    .enumerate()
    {
        let mut damaged = blob.clone();
        let at = damaged
            .windows(4)
            .rposition(|w| w == marker.to_be_bytes())
            .unwrap();
        damaged[at] ^= 1;
        let mut original = CollatorCatalogue::from_postcard(&damaged).unwrap();
        let msg = original.compare("ja", &opts, "a", "b").unwrap_err();
        assert_eq!((original.cache_len(), original.formatter_builds()), (0, 0));
        println!("\n@export_abi\npub fn test_jc_missing_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 256]=fixed_new()");
        println!("\tif jc_missing(tag: b\"ja\", status: {}, edit dst: dst.as_mut_slice())!={}: return false\n\treturn dst.as_slice().eq_at(0,{})",8+i,msg.len(),bytes(&msg));
    }
    let mut invalid = blob.clone();
    assert_eq!(&invalid[46911..46913], &[0xf4, 0x3b]);
    invalid[46911] = 0xf3;
    let mut original = CollatorCatalogue::from_postcard(&invalid).unwrap();
    let msg = original.compare("en", &opts, "a", "b").unwrap_err();
    assert_eq!((original.cache_len(), original.formatter_builds()), (0, 0));
    println!("\n@export_abi\npub fn test_jc_typed_error() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8, 256]=fixed_new()");
    println!("\tif jc_missing(tag: b\"en\", status: 901, edit dst: dst.as_mut_slice())!={}: return false\n\treturn dst.as_slice().eq_at(0,{})",msg.len(),bytes(&msg));
    println!("\n@export_abi\npub fn test_jc_provider() -> bool:\n\tfacets no_gc, fuel\n\tif jc_default_options()!={}: return false\n\tvar table: FixedArray[u32, 32]=fixed_new()",opts.sensitivity as u32+4*opts.numeric as u32);
    for suffix in [
        vec![],
        vec![0],
        vec![0, 0],
        vec![0, 0, 255],
        vec![1, 0, 0],
        vec![1, 2, 4],
        vec![0, 1, 1, 2, 3, 4, 1, 0, 1, 0],
        vec![0, 1, 1, 2, 3, 4, 2, 0, 0],
        vec![0, 1, 1, 2, 3, 4, 0, 2, 0],
        vec![0, 1, 1, 2, 3, 4, 2],
        vec![0, 1, 1, 2, 3, 4, 0, 2],
        vec![0, 1, 1, 2, 3, 4, 0, 0, 1, 1, 255, 0, 0],
        vec![0, 128, 128, 128, 128, 16, 1, 2, 3, 4, 2],
        vec![0, 128, 128, 128, 128, 16, 1, 2, 3, 4, 0, 2],
        vec![0, 1, 1, 2, 3, 4, 0, 0, 128, 128, 128, 128, 16, 1, 255],
        vec![
            0, 1, 1, 2, 3, 4, 0, 0, 128, 128, 128, 128, 16, 0, 0, 255, 255, 255, 255, 16,
        ],
        vec![0, 128, 128, 128, 128, 16],
        vec![1, 0, 128, 128, 128, 128, 16, 1, 2, 3, 4, 1, 0, 0, 0],
        vec![255; 10],
    ] {
        let mut b = b"EXICU02\0".to_vec();
        b.extend(suffix);
        let msg = CollatorCatalogue::from_postcard(&b)
            .err()
            .unwrap_or_default();
        let code = if msg.is_empty() {
            0
        } else if msg.contains("end of buffer") {
            2
        } else if msg.contains("varint") {
            3
        } else if msg.contains("Option") {
            4
        } else if msg.contains("bool") {
            5
        } else if msg.contains("utf-8") {
            6
        } else {
            panic!("{msg}")
        };
        if code != 0 {
            println!(
                "\tif not jc_message(status: {code}, want: {}): return false",
                bytes(&msg)
            );
        }
        let text: String = b.iter().map(|c| format!("\\x{c:02x}")).collect();
        println!(
            "\tif jc_open(b: b\"{text}\", edit table: table.as_mut_slice())!={code}: return false"
        );
    }
    println!("\treturn true");
}
