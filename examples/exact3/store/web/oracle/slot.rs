use super::*;
use codecs::{case, status};
use web::runs::Layout;
use web::{Heads, Slot, UNIT};

// These include the pinned fixtures' actual constructors. The test
// functions remain Cargo's responsibility in the integrated overlay.
mod head_inputs {
    use super::web::*;
    include!(env!("SW_HEADS"));
    pub(super) fn base(heads: [Option<(u64, u64)>; 2]) -> Vec<u8> {
        slots(heads)
    }
    pub(super) fn one(g: u64, r: Option<u64>) -> Vec<u8> {
        unit(g, r)
    }
    pub(super) fn store() -> u128 {
        STORE
    }
}
mod layout_inputs {
    use super::*;
    use web::runs::RunFile;
    include!(env!("SW_LAYOUT"));
    pub(super) fn pair(n: usize) -> (Slot, Layout) {
        (slot(), layout(n))
    }
}

fn head_case(i: usize, b: &[u8], rule: Heads) {
    let store = head_inputs::store();
    let result = web::read_slots_by(b, store, rule);
    let code = result
        .as_ref()
        .map(|_| 0)
        .unwrap_or_else(|e| status(e.clone()));
    let mode = match rule {
        Heads::Sound => 0,
        Heads::Twins => 1,
        Heads::FirstSlot => 2,
        Heads::Above => 3,
    };
    case("heads", i);
    println!("\tvar data: FixedArray[u8, 28672]=fixed_new()\n\tvar dst: FixedArray[u64, 182]=fixed_new()");
    // The slot fixtures are sparse. Retain all bytes through the last
    // nonzero payload octet, then the four checksum bytes.
    for (j, chunk) in b.chunks_exact(UNIT).enumerate() {
        let end = chunk[..4092]
            .iter()
            .rposition(|&x| x != 0)
            .map_or(0, |p| p + 1);
        if end != 0 {
            println!(
                "\tlet p{j}=sa_copy(edit dst: data.as_mut_slice(), pos: {}, src: {})",
                j * UNIT,
                literal(&chunk[..end])
            );
        }
        let sum = u32::from_le_bytes(chunk[4092..].try_into().unwrap());
        println!(
            "\tlet t{j}=sa_word(edit dst: data.as_mut_slice(), pos: {}, n: {sum})",
            j * UNIT + 4092
        );
    }
    println!("\tdst[0]=42");
    if mode == 0 {
        println!("\tif sw_read_slots(b: data.as_slice(), lo: {store}, hi: 0, edit dst: dst.as_mut_slice())!={code}: return false");
    } else {
        println!("\tif sw_read_slots_by(b: data.as_slice(), lo: {store}, hi: 0, rule: {mode}, edit dst: dst.as_mut_slice())!={code}: return false");
    }
    if let Ok(v) = result {
        let at = v.roots.iter().position(|&s| s == Some(v.root)).unwrap();
        let mask = v
            .roots
            .iter()
            .chain(v.heads.iter())
            .enumerate()
            .fold(0u64, |m, (i, s)| m | ((s.is_some() as u64) << i));
        let none = u32::MAX as usize;
        let (newest, oldest) = v.view.class.unwrap_or((none, none));
        let gen = v
            .heads
            .iter()
            .flatten()
            .map(|s| s.generation)
            .max()
            .unwrap_or(0);
        for (k, n) in [
            at as u64,
            v.anchor as u64,
            v.view.durable.unwrap_or(none) as u64,
            newest as u64,
            oldest as u64,
            gen,
            mask,
        ]
        .into_iter()
        .enumerate()
        {
            println!("\tif dst[{k}]!={n}: return false");
        }
        for (j, s) in v.roots.iter().chain(v.heads.iter()).enumerate() {
            if let Some(s) = s {
                println!(
                    "\tif dst[{}]!={} or dst[{}]!={}: return false",
                    9 + j * 25,
                    s.generation,
                    27 + j * 25,
                    s.root
                );
            }
        }
        println!("\treturn true");
    } else {
        println!("\treturn dst[0]==42");
    }
}

fn heads() {
    use head_inputs::{base, one};
    let twins = base([Some((4, 2)), Some((4, 2))]);
    head_case(0, &twins, Heads::Sound);
    head_case(1, &twins, Heads::Twins);
    for (i, pair) in [
        [Some((5, 2)), Some((4, 1))],
        [Some((4, 1)), Some((5, 2))],
        [None, Some((3, 2))],
        [Some((3, 2)), None],
    ]
    .into_iter()
    .enumerate()
    {
        head_case(2 + i, &base(pair), Heads::Sound);
    }
    let mut third = base([Some((4, 1)), None]);
    third[5 * UNIT..6 * UNIT].copy_from_slice(&one(5, Some(2)));
    head_case(6, &third, Heads::Sound);
    head_case(7, &third, Heads::FirstSlot);
    let mut damaged = base([Some((3, 2)), Some((2, 1))]);
    head_case(8, &damaged, Heads::Sound);
    damaged[UNIT + 200] ^= 1;
    head_case(9, &damaged, Heads::Sound);
    head_case(10, &damaged, Heads::Above);
    let mut b = base([None, None]);
    head_case(11, &b, Heads::Sound);
    let root = web::read_root(&b[UNIT..2 * UNIT]).unwrap();
    for (i, s) in [
        Slot { store: 9, ..root },
        Slot {
            generation: 1,
            ..root
        },
        Slot {
            generation: u64::MAX,
            ..root
        },
        Slot {
            epoch: u64::MAX,
            ..root
        },
        Slot {
            next: u32::MAX,
            ..root
        },
        Slot {
            commit: u64::MAX,
            ..root
        },
    ]
    .into_iter()
    .enumerate()
    {
        b[UNIT..2 * UNIT].copy_from_slice(&web::slot_bytes(s, false));
        head_case(12 + i, &b, Heads::Sound);
    }
    let mut b = base([Some((3, 1)), None]);
    let h = Slot {
        generation: 5,
        root: 1,
        durable: 3,
        synced: true,
        ends: [0, 16384],
        ..root
    };
    for (i, other) in [
        Slot {
            durable: 4,
            synced: false,
            ..h
        },
        h,
        Slot { generation: 6, ..h },
        Slot {
            generation: 7,
            ends: [0, 8192],
            ..h
        },
        Slot {
            generation: 8,
            durable: 4,
            ..h
        },
    ]
    .into_iter()
    .enumerate()
    {
        let at = if i < 2 { 4 } else { 6 };
        b[at * UNIT..(at + 1) * UNIT].copy_from_slice(&web::slot_bytes(other, true));
        head_case(18 + i, &b, Heads::Sound);
    }
    head_case(23, &vec![0; 7 * UNIT], Heads::Sound);
}

fn words(s: Slot) -> [u64; 25] {
    [
        s.store as u64,
        (s.store >> 64) as u64,
        s.generation,
        s.epoch,
        s.next.into(),
        s.flags.into(),
        s.logs[0].into(),
        s.files[0].into(),
        s.ids[0],
        s.frames[0],
        s.firsts[0],
        s.epochs[0],
        s.logs[1].into(),
        s.files[1].into(),
        s.ids[1],
        s.frames[1],
        s.firsts[1],
        s.epochs[1],
        s.end,
        s.commit,
        s.root,
        s.ends[0],
        s.ends[1],
        s.durable,
        s.synced as u64,
    ]
}

fn layout_case(i: usize, s: Slot, h: bool, l: Layout) {
    let b = web::layout_slot_bytes(s, h, &l);
    let decoded = web::read_slot(&b, h);
    let layout = if h {
        web::head_layout(&b)
    } else {
        web::read_layout(&b)
    }
    .unwrap();
    case("layout", i);
    println!(
        "\tvar s: FixedArray[u64, 25]=fixed_new()\n\tvar decoded: FixedArray[u64, 25]=fixed_new()"
    );
    println!(
        "\tvar a: FixedArray[u64, 707]=fixed_new()\n\tvar f: FixedArray[u64, 707]=fixed_new()"
    );
    println!(
        "\tvar dst: FixedArray[u8, 4096]=fixed_new()\n\tvar held: FixedArray[u32, 1]=fixed_new()"
    );
    for (j, n) in words(s).into_iter().enumerate() {
        if n != 0 {
            println!("\ts[{j}]={n}");
        }
    }
    if let Some(r) = l.list.root {
        println!(
            "\ta[4]={}\n\ta[5]={}\n\ta[6]={}\n\ta[7]={}",
            r.file, r.offset, r.checksum, l.list.count
        );
    }
    let n = l.files.len();
    println!("\ta[8]={n}");
    // tests/native_parts/layout.rs uses the same fixed arithmetic series.
    println!("\tfor j in 0..<{n}:\n\t\tlet p=27+j*5\n\t\ta[p]=as_u64(j)+2\n\t\ta[p+1]=0x5eed000000000000|as_u64(j)\n\t\ta[p+2]=4096*(as_u64(j)+2)\n\t\ta[p+3]=4096*as_u64(j)\n\t\tif j%3==0: a[p+4]=1");
    println!("\tif not sw_layout_slot_bytes(s: s.as_slice(), head: {h}, fields: a.as_slice(), held: held.as_slice().take(0), hydrated: false, edit dst: dst.as_mut_slice()): return false");
    println!(
        "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
        literal(&b)
    );
    println!("\tif sw_read_slot(b: dst.as_slice(), head: {h}, edit s: decoded.as_mut_slice())!={}: return false",decoded.is_some());
    if let Some(slot) = decoded {
        for (j, n) in words(slot).into_iter().enumerate() {
            println!("\tif decoded[{j}]!={n}: return false");
        }
    }
    println!("\tif not sw_read_layout(b: dst.as_slice(), head: {h}, edit fields: f.as_mut_slice()): return false");
    assert_eq!(l.files, layout.files);
    println!(
        "\tif f[0]!={} or f[2]!={}: return false",
        layout.store as u64, layout.commit
    );
    println!(
        "\tfor j in 3..<{}:\n\t\tif f[j]!=a[j]: return false",
        27 + n * 5
    );
    if i == 1 {
        for count in [137u32, 136] {
            let mut altered = b.clone();
            altered[280..284].copy_from_slice(&count.to_le_bytes());
            let sum = web::crc32(&[&altered[..4092]]);
            altered[4092..].copy_from_slice(&sum.to_le_bytes());
            let want = web::read_slot(&altered, true).is_some();
            println!("\tlet p{count}=sa_word(edit dst: dst.as_mut_slice(), pos: 280, n: {count})");
            println!("\tlet t{count}=sa_word(edit dst: dst.as_mut_slice(), pos: 4092, n: {sum})");
            println!("\tif sw_read_slot(b: dst.as_slice(), head: true, edit s: decoded.as_mut_slice())!={want}: return false");
        }
    }
    if i == 2 {
        println!("\tif not sw_layout_slot_bytes(s: decoded.as_slice(), head: true, fields: f.as_slice(), held: held.as_slice().take(0), hydrated: false, edit dst: dst.as_mut_slice()): return false");
        println!(
            "\tif sa_compare(a: dst.as_slice(), b: {})!=0: return false",
            literal(&b)
        );
    }
    println!("\treturn true");
}

pub fn tests() {
    heads();
    let (s, l) = layout_inputs::pair(136);
    layout_case(0, s, false, l.clone());
    layout_case(1, s, true, l);
    let (_, mut l) = layout_inputs::pair(70);
    l.list = web::runs::list::Tree {
        root: Some(web::parts::table::Ref {
            file: 9,
            offset: 4096,
            checksum: 0x12345678,
        }),
        count: 100,
        levels: vec![],
    };
    layout_case(2, s, true, l);
    let (_, empty) = layout_inputs::pair(0);
    for (i, v) in [
        Slot {
            logs: [2, 4],
            files: [4, 4],
            frames: [4096, 8192],
            firsts: [1, 2],
            ids: [5, 5],
            ends: [0, 0],
            ..s
        },
        Slot {
            logs: [2, 4],
            files: [2, 4],
            frames: [4096, 8192],
            firsts: [1, 2],
            ids: [6, 5],
            end: 8192,
            ..s
        },
        Slot {
            frames: [0, 4100],
            ..s
        },
        Slot { flags: 8, ..s },
        Slot { next: 4, ..s },
    ]
    .into_iter()
    .enumerate()
    {
        layout_case(i + 3, v, true, empty.clone());
    }
    case("limits", 0);
    for n in [0, 135, 136, 137] {
        let (_, layout) = layout_inputs::pair(n);
        println!(
            "\tif sw_fits(files: {n}, overflow: 0, listed: false)!={}: return false",
            web::fits(&layout)
        );
    }
    for n in [0, 24576, 28671, 28672, 28673, u64::MAX] {
        let code = web::slots_length(n).map(|_| 0).unwrap_or_else(status);
        println!("\tif sw_slots_length({n})!={code}: return false");
    }
    for data in [
        format::header(1),
        web::slot_bytes(s, false)[..16].to_vec(),
        random(24),
    ] {
        let code = web::slots_version(&data).map(|_| 0).unwrap_or_else(status);
        println!(
            "\tif sw_slots_version({})!={code}: return false",
            literal(&data)
        );
    }
    println!("\tvar dst: FixedArray[u8, 11]=fixed_new()");
    println!(
        "\tlet n=sw_log_name(file: {}, edit dst: dst.as_mut_slice())",
        s.files[1]
    );
    println!(
        "\treturn sa_compare(a: dst.as_slice().take(n), b: {})==0",
        literal(s.log_name(1).as_bytes())
    );
}

pub fn meters() {
    crate::work::tests(
        |head| head_inputs::one(2, head.then_some(1)),
        || head_inputs::base([Some((3, 1)), Some((4, 2))]),
    );
}
