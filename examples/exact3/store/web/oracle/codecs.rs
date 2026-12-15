use super::*;
use exact_store_api::Refusal;

pub fn status(error: Refusal) -> u32 {
    match error {
        Refusal::UnsupportedFormat { version } => 65536 + version,
        Refusal::NotAByteStore => 131072,
        Refusal::CannotRecover(s) => {
            131073
                + [
                    "incomplete file header",
                    "file header checksum failed",
                    "invalid native file header",
                    "invalid native tear unit",
                    "invalid partition selector",
                    "run file header is cut short",
                    "invalid native run file header",
                    "run file is not the one the root names",
                    "run file's header and root entry differ on its kind",
                    "invalid manifest slot",
                    "invalid slots file length",
                    "no valid native root slot",
                    "root does not identify the selected store",
                    "two native heads have one generation",
                    "a head names a root above every valid root slot: the root slot was damaged",
                    "the root generation cannot advance",
                    "the epoch cannot advance",
                    "the last commit cannot advance",
                    "the next file number cannot advance",
                    "a native head names a missing durable head",
                    "a native head class has unequal ends",
                    "manifest generations are tied",
                    "invalid first log unit",
                    "complete log record does not follow its predecessor",
                    "complete log record has invalid entries or continuation",
                    "a surviving record proves that flushed log data is missing",
                    "missing initial log unit",
                    "invalid native log header",
                    "expected native log",
                    "log header names another file",
                    "short log header",
                    "an engine log header holds more than its fields",
                    "a root names a segment frame that is not there",
                    "a group's copy disagrees with its primary",
                    "the group origin could not reach the named segment",
                    "a later barrier witnesses damage before it",
                    "a frame's logical offset breaks the log",
                    "a frozen segment's chain ends short of the end its root names",
                    "run length differs from its manifest",
                    "run footer is missing",
                    "manifest names a file with a damaged run header",
                    "manifest names a file that is not a run",
                    "run footer failed validation",
                    "run footer counts more deletes than rows",
                    "the oldest run holds deletes",
                    "run footer disagrees with its manifest's first commit",
                    "runs are out of order",
                    "run index page checksum failed",
                    "run index page failed validation",
                    "run maximum key length is invalid",
                ]
                .iter()
                .position(|&x| x == s)
                .unwrap_or_else(|| panic!("{s}")) as u32
        }
        e => panic!("{e:?}"),
    }
}

pub fn case(suite: &str, n: usize) {
    println!("@export_abi\npub fn test_sw_{suite}_{n}() -> bool:\n\tfacets no_gc, fuel");
}

fn header_cases() {
    let mut cases: Vec<_> = (0..=16).map(|n| format::header(1)[..n].to_vec()).collect();
    for (kind, unit) in LATER.into_iter().chain([(1, 0), (2, 12), (3, 0), (3, 12)]) {
        let mut b = format::header(1);
        b[10] = kind;
        b[11] = unit;
        cases.push(b.clone());
        let sum = format::checksum(&[&b[..12]]);
        b[12..].copy_from_slice(&sum.to_le_bytes());
        cases.push(b);
    }
    cases.extend([random(7), random(32), web::run_header(u128::MAX, 9, true)]);
    for (i, b) in cases.into_iter().enumerate() {
        case("header", i);
        let kind = format::kind(&b).map(u32::from).unwrap_or_else(status);
        let v = web::header_version(&b).map(u32::from).unwrap_or(u32::MAX);
        let mut dst = b.clone();
        let k = web::change_header(&mut dst, 1, 7)
            .map(u32::from)
            .unwrap_or_else(status);
        println!("\tlet data={}", literal(&b));
        println!("\tif sw_kind(data)!={kind} or sw_header_version(data)!={v}: return false");
        println!("\tvar buf: FixedArray[u8, 64]=fixed_new()");
        println!("\tlet n=sa_copy(edit dst: buf.as_mut_slice(), pos: 0, src: data)");
        println!("\tif sw_change_header(edit b: buf.as_mut_slice().take_mut(n), before: 1, after: 7)!={k}: return false");
        println!(
            "\treturn sa_compare(a: buf.as_slice().take(n), b: {})==0",
            literal(&dst)
        );
    }
}

fn entries() {
    for (i, key) in [
        &b""[..],
        b"key",
        b"\0exact-store\0x",
        &[255; 1024],
        &[7; 1025],
    ]
    .into_iter()
    .enumerate()
    {
        for (j, val) in [None, Some(&b""[..]), Some(&b"abc\0\xff"[..])]
            .into_iter()
            .enumerate()
        {
            let mut b = vec![];
            format::encode_entry(&mut b, key, val);
            case("entry", i * 3 + j);
            println!("\tvar dst: FixedArray[u8, 1040]=fixed_new()");
            println!("\tlet n=sw_encode_entry(key: {}, value: {}, deleted: {}, edit dst: dst.as_mut_slice())",literal(key),literal(val.unwrap_or_default()),val.is_none());
            println!(
                "\tif n!={} or sa_compare(a: dst.as_slice().take(n), b: {})!=0: return false",
                b.len(),
                literal(&b)
            );
            println!("\tvar fields: FixedArray[u32, 2]=fixed_new()");
            for size in [0, 5, b.len() - 1, b.len()] {
                let mut tail = &b[..size];
                let pair = format::decode_entry(&mut tail);
                let used = size - tail.len();
                println!("\tif sw_decode_entry(b: dst.as_slice().take({size}), edit fields: fields.as_mut_slice())!={used}: return false");
                if let Some((key, value)) = pair {
                    println!(
                        "\tif fields[0]!={} or fields[1]!={}: return false",
                        key.len(),
                        value.map_or(u32::MAX, |v| v.len() as u32)
                    );
                }
            }
            println!("\treturn true");
        }
    }
}

fn identities() {
    for (i, b) in random(4 * 40).chunks_exact(40).enumerate() {
        let partition = u128::from_le_bytes(b[..16].try_into().unwrap());
        let store = u128::from_le_bytes(b[16..32].try_into().unwrap());
        let id = u64::from_le_bytes(b[32..].try_into().unwrap());
        let p = partition as u64;
        let q = (partition >> 64) as u64;
        let lo = store as u64;
        let hi = (store >> 64) as u64;
        let selector = web::selector_bytes(web::Selector { partition, store });
        let values = i % 2 == 0;
        let run = web::run_header(store, id, values);
        case("identity", i);
        println!("\tvar dst: FixedArray[u8, 64]=fixed_new()");
        println!("\tvar ids: FixedArray[u64, 4]=fixed_new()");
        println!("\tif not sw_selector_bytes(part_lo: {p}, part_hi: {q}, store_lo: {lo}, store_hi: {hi}, edit dst: dst.as_mut_slice()): return false");
        println!(
            "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
            literal(&selector)
        );
        for n in [0, 63, 64] {
            let code = web::read_selector(&selector[..n])
                .map(|_| 0)
                .unwrap_or_else(status);
            println!("\tif sw_read_selector(b: dst.as_slice().take({n}), edit ids: ids.as_mut_slice())!={code}: return false");
        }
        println!("\tif ids[0]!={p} or ids[1]!={q} or ids[2]!={lo} or ids[3]!={hi}: return false");
        println!("\tdst[54]=1");
        println!("\tif sw_read_selector(b: dst.as_slice(), edit ids: ids.as_mut_slice())!=131077: return false");
        println!("\tif not sw_run_header(lo: {lo}, hi: {hi}, id: {id}, values: {values}, edit dst: dst.as_mut_slice()): return false");
        println!(
            "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
            literal(&run)
        );
        for (len, file, v) in [
            (0, id, values),
            (63, id, values),
            (64, id, values),
            (64, id ^ 1, values),
            (64, id, !values),
        ] {
            let code = web::run_file(&run[..len], store, file, v)
                .map(|_| 0)
                .unwrap_or_else(status);
            println!("\tif sw_run_file(b: dst.as_slice().take({len}), lo: {lo}, hi: {hi}, id: {file}, values: {v})!={code}: return false");
        }
        println!("\tdst[17]=1\n\treturn sw_run_file(b: dst.as_slice(), lo: {lo}, hi: {hi}, id: {id}, values: {values})==131079");
    }
}

fn manifest() {
    for (i, [a, b]) in [[0, 0], [0, 2], [5, 0], [u32::MAX, 7]]
        .into_iter()
        .enumerate()
    {
        let base = web::manifest_shown(99, 13, 9, [a, b]).unwrap();
        let logs = web::manifest_logs(&base, [a, b], 55).unwrap();
        let changed = web::manifest_with(&base, [a, b], 22, 19, 17).unwrap();
        case("manifest", i);
        println!(
            "\tvar dst: FixedArray[u8, 184]=fixed_new()\n\tvar f: FixedArray[u64, 12]=fixed_new()"
        );
        println!("\tlet base={}", literal(&base));
        println!("\tif not sw_manifest_shown(generation: 99, epoch: 13, next: 9, frozen: {a}, live: {b}, edit dst: dst.as_mut_slice()): return false");
        println!("\tif sa_compare(a: dst.as_slice(), b: base)!=0: return false");
        println!("\tif not sw_manifest_logs(b: base, frozen: {a}, live: {b}, first: 55, edit dst: dst.as_mut_slice()): return false");
        println!(
            "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
            literal(&logs)
        );
        println!("\tif not sw_manifest_with(b: base, frozen: {a}, live: {b}, first: 22, epoch: 19, next: 17, edit dst: dst.as_mut_slice()): return false");
        println!(
            "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
            literal(&changed)
        );
        for pos in [None, Some(12), Some(36), Some(40), Some(180)] {
            let mut data = changed.clone();
            if let Some(p) = pos {
                data[p] ^= 128;
            }
            let result = web::manifest_files(&data);
            let code = result
                .as_ref()
                .map(|_| 0)
                .unwrap_or_else(|e| status(e.clone()));
            println!("\tif sw_manifest_files(b: {}, edit fields: f.as_mut_slice())!={code}: return false",literal(&data));
            if let Ok((g, r, l, first, next)) = result {
                for (j, n) in [
                    g,
                    first,
                    next.into(),
                    l[0].into(),
                    l[1].into(),
                    r.len() as u64,
                ]
                .into_iter()
                .enumerate()
                {
                    println!("\tif f[{j}]!={n}: return false");
                }
            }
        }
        println!("\treturn true");
    }
}

pub fn tests() {
    header_cases();
    entries();
    identities();
    manifest();
    case("bounds", 0);
    for off in [
        0,
        1,
        4095,
        4096,
        4097,
        u64::MAX - 4095,
        u64::MAX - 4094,
        u64::MAX,
    ] {
        let answer = format::boundary(off).unwrap_or(u64::MAX);
        println!("\tif sw_boundary({off})!={answer}: return false");
    }
    use exact_store_files::Refusal::*;
    for (i, e) in [
        NotFound,
        ShortRead,
        NoSpace,
        Host("io".into()),
        AccessDenied("denied".into()),
    ]
    .into_iter()
    .enumerate()
    {
        let want = match format::file_error(e) {
            Refusal::CannotRecover(_) => 13,
            Refusal::Full => 6,
            Refusal::HostFailure(_) => 7,
            Refusal::AccessDenied(_) => 8,
            _ => unreachable!(),
        };
        println!("\tif sw_file_error({})!={want}: return false", i + 1);
    }
    for (s, r, p) in [
        (183, 6, 9999999),
        (184, 3, 9999999),
        (184, 4, 4194304),
        (184, 4, 4194305),
        (184, 7, 9999999),
        (184, 6, 9999999),
    ] {
        let opt = exact_store_web::Options {
            slice_bytes: s,
            list_runs: r,
            backpressure_bytes: p,
            ..Default::default()
        };
        let result = exact_store_web::WebDirectory::with_options((), opt);
        let code = match result {
            Ok(_) => 0,
            Err(Refusal::HostFailure(e)) if e.starts_with("maintenance") => 1,
            Err(Refusal::HostFailure(e)) if e.starts_with("the list") => 2,
            Err(Refusal::HostFailure(e)) if e.starts_with("backpressure") => 3,
            _ => panic!(),
        };
        println!("\tif sw_validate_options(slice_bytes: {s}, list_runs: {r}, backpressure_bytes: {p})!={code}: return false");
    }
    println!("\treturn true");
    case("wide", 0);
    let b = random(321);
    println!("\tvar t: FixedArray[u32, 4096]=fixed_new()\n\tif not sw_wide_new(edit tables: t.as_mut_slice()): return false\n\tlet b={}",literal(&b));
    println!("\tvar dst: FixedArray[u8, 321]=fixed_new()");
    let wide = format::Wide::new();
    for n in [0, 1, 15, 16, 17, 31, 32, 128, 321] {
        let want = format::checksum_by(Some(&wide), &b[..n]);
        println!("\tif sw_wide_update(tables: t.as_slice(), prior: 0, bytes: b.take({n}))!={want}: return false");
        println!("\tif sw_extend(prior: 0, bytes: b.take({n}), edit dst: dst.as_mut_slice())!={want}: return false");
    }
    println!("\treturn sa_compare(a: b, b: dst.as_slice())==0");
}

pub fn words() {
    let bytes = random(36);
    for (i, p) in [0, 1, 28, 29, 36, 37, usize::MAX].into_iter().enumerate() {
        case("words", i);
        println!("\tvar dst: FixedArray[u8, 8]=fixed_new()");
        let expected = format::word::<8>(&bytes, p);
        println!(
            "\tif sw_word(b: {}, pos: {p}, edit dst: dst.as_mut_slice())!={}: return false",
            literal(&bytes),
            expected.is_some()
        );
        println!(
            "\treturn sa_compare(a: dst.as_slice(), b: {})==0",
            literal(&expected.unwrap_or([0; 8]))
        );
    }
    for (i, b) in [
        web::selector_bytes(web::Selector {
            partition: 1,
            store: 2,
        }),
        web::slot_bytes(web::Slot::default(), false),
        web::slot_bytes(web::Slot::default(), true),
    ]
    .into_iter()
    .enumerate()
    {
        case("prefix", i);
        println!("\tvar dst: FixedArray[u8, 16]=fixed_new()");
        println!(
            "\tif not sw_native_header(kind: {}, edit dst: dst.as_mut_slice()): return false",
            b[10]
        );
        println!(
            "\treturn sa_compare(a: dst.as_slice(), b: {})==0",
            literal(&b[..16])
        );
    }
}
