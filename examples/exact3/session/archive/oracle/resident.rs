// The store supplies the actual compact spill, visibility of displaced
// entries and payload sizes. Rust slices model the page loan contract,
// which the stock store does not expose.
fn resident_vectors() {
    use exact_studio::api as st;
    use values::Tape;

    let mut e = make_entry(13, 1, "");
    let minimum = Tape::header(&e, true, 0).words.len();
    let mut s = AbandonedStore::new(1, 2000);
    e.capability.kind = Kind::Durable(Recovery::Unknown);
    e.why.issued.input = Input::Other {
        kind: "x".repeat(4096),
    };
    let full = Tape::from_entry(&e, 0);
    s.insert(e.clone());
    let visible = s.get_ram(13, 1).is_some();
    s.insert(make_entry(13, 2, ""));
    let displaced = s.get_ram(13, 1).is_some();
    let [(cap, why, seq)] = s
        .read_segment_records(s.active_segment)
        .unwrap()
        .try_into()
        .unwrap_or_else(|_: Vec<SpillRecord>| panic!("expected one spill"));
    assert_eq!(cap, e.capability);
    assert!(why.is_none());
    let compact = Tape::header(&e, why.is_some(), seq);
    let n = compact.words.len();
    println!("pub fn test_ses_archive_rust_compact() -> bool:");
    println!(
        "\tvar src: FixedArray[u64,{n}]=fixed_new()\n\tvar dst: FixedArray[u64,{n}]=fixed_new()"
    );
    for (i, v) in full.words[..n].iter().enumerate() {
        println!("\tsrc[{i}]={v}");
    }
    println!("\tlet entry=SesAbandoned(capability: 1, requested: SES_AR_WIDE, sequence: {seq})");
    println!("\tif ses_archive_compact(entry:, words: src.as_slice(), edit dst: dst.as_mut_slice())!={n}: return false");
    for (i, v) in compact.words.iter().enumerate() {
        println!("\tif dst[{i}]!={v}: return false");
    }
    println!("\treturn true");

    println!("pub fn test_ses_archive_rust_displaced() -> bool:");
    println!("\tvar a: FixedArray[u64,16980]=fixed_new()");
    println!("\tif not ses_archive_new(edit s: a.as_mut_slice(), ram: 1, disk: 2000, session: 8, epoch: 5): return false");
    println!("\tvar cell=ses_borrow_empty()\n\tvar old=cell.entry");
    for (g, payload, expected) in [(1, 9, visible), (2, 10, displaced)] {
        println!("\tif ses_archive_insert(edit s: a.as_mut_slice(), session: 42, generation: {g}, owner: 7, kind: {}, ticket: 13, payload: {payload})!=1: return false", if g==1 {3} else {0});
        if g == 1 {
            println!("\tif ses_archive_assign(s: a.as_slice(), slot: 1, edit cell:, edit displaced: old)!=1: return false");
        }
        println!("\tif (ses_archive_access(s: a.as_slice(), slot: 1, cell:, generation: 1)!=0)!={expected}: return false");
    }
    println!("\treturn true");

    let mut entry = make_entry(7, 0, "");
    entry.why.issued.input = Input::Studio(st::Op::Declare(vec![st::Scenario {
        name: String::new(),
        host: String::new(),
        url: String::new(),
        prefix: vec![],
        fixture: vec![],
        reads: vec![],
        cached: None,
    }]));
    let base = Tape::from_entry(&entry, 0);
    if let Input::Studio(st::Op::Declare(rows)) = &mut entry.why.issued.input {
        rows[0].prefix = (base.words.len()..65536).map(|_| st::Input::Back).collect();
        rows[0].name = "x".repeat(524289 - base.text.len());
    }
    let tape = Tape::from_entry(&entry, 0);
    let words = tape.words.chunks(65536).collect::<Vec<_>>();
    let bytes = tape.text.chunks(524288).collect::<Vec<_>>();
    assert_eq!((tape.words.len(), tape.text.len()), (65536, 524289));
    println!("pub fn test_ses_archive_rust_chunks() -> bool:");
    println!("\tlet entry=SesAbandoned(capability: 1, requested: SES_AR_FOREIGN, sequence: 0)");
    println!("\tvar item=ses_pages_begin(value: entry, first: 0)");
    for len in [minimum - 1, minimum] {
        let fits = full.words[..len].get(minimum - 1).is_some();
        println!("\tif ses_archive_plan(entry:, words: {len}, bytes: 0, edit item:)!={fits}: return false");
    }
    println!(
        "\tif not ses_archive_plan(entry:, words: {}, bytes: {}, edit item:): return false",
        tape.words.len(),
        tape.text.len()
    );
    let count = words.len() + bytes.len();
    println!("\tif item.count!={count}: return false");
    let mut first = 0;
    for (i, chunk) in bytes.iter().enumerate() {
        let id = words.len() + i + 1;
        println!("\tlet row{i}=ses_archive_page(item:, channel: 1, at: {first})");
        println!(
            "\tif row{i}.page!={id} or row{i}.first!={first} or row{i}.size!={}: return false",
            chunk.len()
        );
        first += chunk.len();
    }
    for available in [bytes.len(), bytes.len() - 1] {
        let page = bytes[..available].get(bytes.len() - 1).map_or(0, |_| count);
        println!("\titem.count={}\n\tif ses_archive_page(item:, channel: 1, at: {}).page!={page}: return false",words.len()+available,first-1);
    }
    println!("\treturn true");
}
