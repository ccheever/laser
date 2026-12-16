use super::*;
use codecs::case;

pub fn tests() {
    slot_checks();
    layouts();
    headers();
    words();
    manifests();
    cpu();
    wide();
    // First disagreement in the Castagnoli negative control.
    let bytes = random(308);
    let b = &bytes[..1];
    let crc = web::crc32(&[b]);
    let other = format::checksum(&[b]);
    assert_ne!(crc, other);
    case("castseed", 0);
    println!("\tlet data={}", literal(b));
    println!("\treturn sw_crc_eight(prior: 0, bytes: data)=={crc} and sw_checksum(prior: 0, bytes: data)=={other}");
}

fn words() {
    let b = random(17);
    case("edges_format", 0);
    println!("\tlet data={}\n\tvar a: FixedArray[u32,1]=fixed_new()\n\tvar b: FixedArray[u64,1]=fixed_new()",literal(&b));
    for at in [0, 1, 9, 10, 13, 14, 17, 18, usize::MAX] {
        let v = format::u32_at(&b, at);
        println!(
            "\tif sw_a_u32_at(b: data, pos: {at}, edit value: a.as_mut_slice())!={}: return false",
            v.is_some()
        );
        if let Some(n) = v {
            println!("\tif a[0]!={n}: return false");
        }
        let v = format::u64_at(&b, at);
        println!(
            "\tif sw_a_u64_at(b: data, pos: {at}, edit value: b.as_mut_slice())!={}: return false",
            v.is_some()
        );
        if let Some(n) = v {
            println!("\tif b[0]!={n}: return false");
        }
    }
    for value in [None, Some(&b[..])] {
        let mut bytes = vec![];
        format::encode_entry(&mut bytes, b"k", value);
        println!(
            "\tif sw_a_entry_size(key: 1, value: 17, deleted: {})!={}: return false",
            value.is_none(),
            bytes.len()
        );
    }
    println!("\treturn true");
}

fn manifests() {
    let empty = web::manifest_shown(99, 13, 9, [0, 0]).unwrap();
    let mut full = empty.clone();
    full[36..].fill(0);
    full[36] = 6;
    for i in 0..6 {
        full[40 + 16 * i] = i as u8 + 1;
    }
    full[136] = 2;
    full[140] = 3;
    full[144] = 4;
    full[148] = 99;
    let crc = format::checksum(&[&full[..156]]);
    full[156..160].copy_from_slice(&crc.to_le_bytes());
    let mut bad = full.clone();
    bad[156] ^= 1;
    let mut too_many = full.clone();
    too_many[36] = 7;
    let mut extra = empty.clone();
    extra.push(0);
    let mut logs = full.clone();
    logs[136] = 3;
    for (i, b) in [
        empty.as_slice(),
        &empty[..183],
        &empty[..12],
        &extra,
        &full,
        &bad,
        &too_many,
        &logs,
    ]
    .iter()
    .enumerate()
    {
        case("edges_manifest", i);
        println!("\tvar dst: FixedArray[u8,184]=fixed_new()\n\tvar f: FixedArray[u64,12]=fixed_new()\n\tlet b={}",literal(b));
        let result = web::manifest_files(b);
        let code = result
            .as_ref()
            .map(|_| 0)
            .unwrap_or_else(|e| codecs::status(e.clone()));
        println!(
            "\tif sw_manifest_files(b: b, edit fields: f.as_mut_slice())!={code}: return false"
        );
        if let Ok((_, runs, _, _, _)) = result {
            for (j, id) in runs.iter().enumerate() {
                println!("\tif f[{}]!={id}: return false", j + 6);
            }
            println!("\tif sw_manifest_files(b: b, edit fields: f.as_mut_slice().take_mut({}))!=SW_NONE: return false",5+runs.len());
        }
        let accepts = web::manifest_logs(b, [1, 2], 44).is_some();
        println!("\tif sw_manifest_logs(b: b, frozen: 1, live: 2, first: 44, edit dst: dst.as_mut_slice())!={accepts}: return false");
        println!("\tif sw_manifest_with(b: b, frozen: 1, live: 2, first: 44, epoch: 13, next: 9, edit dst: dst.as_mut_slice())!={accepts}: return false");
        println!("\treturn true");
    }
}

fn cpu() {
    let data = random(129);
    let cpu = matches!(format::Wide::for_reads(), format::Wide::Instructions(_));
    case("edges_work", 0);
    println!("\tif sw_a_table_bytes(sw_a_form(op: 0, available: {cpu}, testing: false, size: 0))!={}: return false",format::WIDE_BYTES);
    println!(
        "\tif sw_a_form(op: 1, available: {cpu}, testing: false, size: 0)!={}: return false",
        if cpu { 2 } else { 1 }
    );
    for n in [0, 1, 127, 128, 129] {
        let mut dst = vec![];
        format::READ_BYTES.take();
        format::Checksum::default().extend(&mut dst, &data[..n]);
        let work = format::READ_BYTES.take();
        let form = if work[2] > 0 { 2 } else { 0 };
        println!("\tif sw_a_form(op: 2, available: {cpu}, testing: false, size: {n})!={form}: return false");
        println!("\tvar dst{n}: FixedArray[u8,129]=fixed_new()");
        println!("\tif not sw_a_copy(bytes: {}, edit dst: dst{n}.as_mut_slice().take_mut({n})): return false",literal(&data[..n]));
        println!(
            "\tif sa_compare(a: dst{n}.as_slice().take({n}), b: {})!=0: return false",
            literal(&dst)
        );
    }
    println!("\treturn true");
    for (i, ieee) in [false, true].into_iter().enumerate() {
        case("edges_work", i + 1);
        println!(
            "\tlet data={}\n\tvar req: FixedArray[u64,2]=fixed_new()",
            literal(&data[..23])
        );
        let base = if ieee { 3 } else { 1 };
        for (pos, width) in [
            (0, 8),
            (8, 8),
            (16, 1),
            (17, 1),
            (18, 1),
            (19, 1),
            (20, 1),
            (21, 1),
            (22, 1),
        ] {
            let n = if width == 8 {
                format::u64_at(&data, pos).unwrap()
            } else {
                data[pos].into()
            };
            let op = if width == 8 { base + 1 } else { base };
            println!("\tif sw_a_instruction(ieee: {ieee}, bytes: data, edit request: req.as_mut_slice())!={op}: return false");
            println!("\tif req[0]!={} or req[1]!={n}: return false", pos + width);
        }
        println!("\treturn sw_a_instruction(ieee: {ieee}, bytes: data, edit request: req.as_mut_slice())==0");
    }
    for (i, (native, hw)) in [(true, true), (true, false), (false, false)]
        .into_iter()
        .enumerate()
    {
        case("edges_work", i + 3);
        println!("\tvar s: FixedArray[u64,4]=fixed_new()\n\ts[3]=11");
        let parts = [&data[..13], &[], &data[13..]];
        let mut bytes = &[][..];
        for at in 0..=parts.len() {
            let sum = web::crc32(&parts[..at]);
            let op = if at == parts.len() {
                0
            } else if hw {
                2
            } else if native {
                1
            } else {
                3
            };
            let reply = if hw { !sum } else { 0 };
            let total = if native {
                11 + parts[..at].iter().map(|b| b.len()).sum::<usize>()
            } else {
                11
            };
            println!("\tif sw_a_ieee_next(edit state: s.as_mut_slice(), count: 3, native: {native}, instructions: {hw}, bytes: {}, reply: {reply})!={op}: return false",literal(bytes));
            println!("\tif s[1]!={at} or s[2]!={sum} or s[3]!={total}: return false");
            if let Some(b) = parts.get(at) {
                bytes = b;
            }
        }
        println!("\treturn true");
    }
}

fn wide() {
    let mut wide = format::Wide::new();
    wide.corrupt(15, 255);
    let b = [0; 16];
    let expected = format::checksum_by(Some(&wide), &b);
    case("edges_crc", 0);
    println!("\tvar t: FixedArray[u32,4096]=fixed_new()");
    println!("\tif sw_wide_new(edit tables: t.as_mut_slice().take_mut(4095)): return false");
    println!("\tif not sw_wide_new(edit tables: t.as_mut_slice()): return false");
    println!(
        "\tif not sw_corrupt(edit tables: t.as_mut_slice(), table: 15, index: 255): return false"
    );
    println!(
        "\treturn sw_wide_update(tables: t.as_slice(), prior: 0, bytes: {})=={expected}",
        literal(&b)
    );
}

fn headers() {
    let selector = web::selector_bytes(web::Selector {
        partition: 1,
        store: 2,
    });
    let run = web::run_header(2, 7, false);
    for (i, (image, at)) in [
        (&selector, 48),
        (&selector, 52),
        (&run, 17),
        (&run, 16),
        (&run, 0),
        (&run, 36),
    ]
    .into_iter()
    .enumerate()
    {
        let mut b = image.clone();
        b[at] ^= 2;
        let sum = web::crc32(&[&b[..60]]);
        b[60..].copy_from_slice(&sum.to_le_bytes());
        case("edges_header", i);
        if i < 2 {
            let code = web::read_selector(&b)
                .map(|_| 0)
                .unwrap_or_else(codecs::status);
            println!("\tvar ids: FixedArray[u64,4]=fixed_new()\n\treturn sw_read_selector(b: {}, edit ids: ids.as_mut_slice())=={code}",literal(&b));
        } else {
            let code = web::run_file(&b, 2, 7, false)
                .map(|_| 0)
                .unwrap_or_else(codecs::status);
            println!(
                "\treturn sw_run_file(b: {}, lo: 2, hi: 0, id: 7, values: false)=={code}",
                literal(&b)
            );
        }
    }
    for (i, head) in [false, true].into_iter().enumerate() {
        let data = web::slot_bytes(web::Slot::default(), head);
        case("edges_header", i + 6);
        println!("\tvar b: FixedArray[u8,4096]=fixed_new()\n\tlet n=sa_copy(edit dst: b.as_mut_slice(), pos: 0, src: {})",literal(&data[..16]));
        println!(
            "\treturn sw_covered(b: b.as_slice(), kind: {}, size: 4096, used: 284)",
            data[10]
        );
    }
}

fn layouts() {
    use web::{
        parts::table::Ref,
        runs::{Layout, RunFile},
    };
    let mut l = Layout::default();
    let r = Ref {
        file: 7,
        offset: 8192,
        checksum: 33,
    };
    case("edges_layout", 0);
    for (n, listed, count) in [
        (0, true, 1),
        (1, true, 1),
        (136, true, 1),
        (137, true, 1),
        (136, false, 1),
        (136, true, 0),
    ] {
        l.files.resize(n, RunFile::stated(3, 5, 8192, 1));
        l.list.root = listed.then_some(r);
        l.list.count = count;
        println!(
            "\tif sw_fits(files: {n}, overflow: {count}, listed: {listed})!={}: return false",
            web::fits(&l)
        );
    }
    println!("\treturn true");
    let mut l = Layout::default();
    l.tables.push(r);
    let b = web::layout_slot_bytes(web::Slot::default(), false, &l);
    for (i, (at, v)) in [(152, 7), (152, 0), (184, 6), (252, 1), (268, 1), (212, 1)]
        .into_iter()
        .enumerate()
    {
        let mut bytes = b.clone();
        bytes[at] = v;
        let result = web::read_layout(&bytes);
        case("edges_layout", i + 1);
        println!(
            "\tvar b: FixedArray[u8,4096]=fixed_new()\n\tvar f: FixedArray[u64,27]=fixed_new()"
        );
        println!(
            "\tlet p=sa_copy(edit dst: b.as_mut_slice(), pos: 0, src: {})",
            literal(&bytes[..272])
        );
        println!("\tif sw_read_layout(b: b.as_slice(), head: false, edit fields: f.as_mut_slice())!={}: return false",result.is_some());
        if let Some(layout) = result {
            println!(
                "\tif f[3]!={} or f[9]!=7 or f[10]!=8192 or f[11]!=33: return false",
                layout.tables.len()
            );
        }
        println!("\treturn true");
    }
}

fn slot_checks() {
    let store = (3u128 << 64) | 7;
    let base = web::Slot {
        store,
        generation: 7,
        next: 6,
        logs: [2, 4],
        files: [2, 4],
        ids: [7, 5],
        frames: [4096, 8192],
        firsts: [1, 5],
        epochs: [3, 7],
        end: 8192,
        root: 1,
        durable: 2,
        ..Default::default()
    };
    let shared = web::Slot {
        files: [4, 4],
        ids: [5, 5],
        end: 0,
        ..base
    };
    let lone = web::Slot {
        logs: [0, 4],
        files: [0, 4],
        ids: [0, 5],
        frames: [0, 4096],
        firsts: [0, 1],
        epochs: [0, 7],
        end: 0,
        ..base
    };
    let mut inputs = vec![
        base,
        shared,
        lone,
        web::Slot {
            generation: 0,
            ..base
        },
        web::Slot {
            generation: u64::MAX,
            ..base
        },
        web::Slot { root: 0, ..base },
        web::Slot { durable: 7, ..base },
        web::Slot { durable: 6, ..base },
        web::Slot { flags: 4, ..base },
        web::Slot { flags: 3, ..base },
        web::Slot {
            logs: [4, 4],
            ..base
        },
        web::Slot {
            logs: [5, 4],
            ..base
        },
        web::Slot {
            logs: [2, 0],
            ..base
        },
        web::Slot { next: 4, ..base },
        web::Slot {
            files: [2, 6],
            ..base
        },
        web::Slot {
            files: [0, 4],
            ..base
        },
        web::Slot {
            ids: [7, 0],
            ..base
        },
        web::Slot {
            firsts: [0, 5],
            ..base
        },
        web::Slot { end: 4096, ..base },
        web::Slot { end: 4097, ..base },
        web::Slot {
            end: 12582912,
            ..base
        },
        web::Slot {
            end: 12587008,
            ..base
        },
        web::Slot {
            ids: [1, 5],
            ..shared
        },
        web::Slot {
            frames: [8192, 8192],
            ..shared
        },
        web::Slot {
            ends: [8, 9],
            ..shared
        },
        web::Slot { end: 1, ..shared },
        web::Slot {
            files: [1, 4],
            ..lone
        },
        web::Slot {
            ids: [1, 5],
            ..lone
        },
        web::Slot {
            frames: [4096, 4096],
            ..lone
        },
        web::Slot {
            firsts: [1, 1],
            ..lone
        },
        web::Slot {
            epochs: [1, 7],
            ..lone
        },
        web::Slot { end: 1, ..lone },
    ];
    for frame in [0, 4095, 4096, 4097, 12582912, 12587008] {
        inputs.push(web::Slot {
            frames: [0, frame],
            ..lone
        });
    }
    assert_eq!(inputs.len(), 38);
    inputs.push(base);
    for (i, s) in inputs.into_iter().enumerate() {
        let mut b = web::slot_bytes(s, true);
        if i == 38 {
            b[4095] ^= 1;
        }
        let ok = web::read_head(&b, store).is_some();
        let value = web::read_slot(&b, true).is_some();
        case("edges_slot", 100 + i);
        println!(
            "\tvar b: FixedArray[u8,4096]=fixed_new()\n\tvar s: FixedArray[u64,25]=fixed_new()"
        );
        println!(
            "\tlet p=sa_copy(edit dst: b.as_mut_slice(), pos: 0, src: {})",
            literal(&b[..184])
        );
        println!(
            "\tlet q=sa_copy(edit dst: b.as_mut_slice(), pos: 4092, src: {})",
            literal(&b[4092..])
        );
        println!("\tif sw_read_slot(b: b.as_slice(), head: true, edit s: s.as_mut_slice())!={value}: return false");
        if i == 0 {
            println!("\tif sw_read_head(b: b.as_slice(), lo: 7, hi: 4, edit s: s.as_mut_slice()): return false");
            println!("\tif sw_read_head(b: b.as_slice(), lo: 8, hi: 3, edit s: s.as_mut_slice()): return false");
            println!("\tif sw_read_head(b: b.as_slice(), lo: 7, hi: 3, edit s: s.as_mut_slice().take_mut(24)): return false");
        }
        println!(
            "\treturn sw_read_head(b: b.as_slice(), lo: 7, hi: 3, edit s: s.as_mut_slice())=={ok}"
        );
    }
}
