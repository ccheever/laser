// Marshal the pinned K tables into Rust constants for the unmodified consumers.
#![allow(dead_code, unused_imports)]
include!("abi/catalogue.rs");
fn word(g: u32, i: u32) -> String {
    let mut dst = [0; 128];
    let n = cp_catalogue_word(g, i, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
type Tables = [Vec<(String, u32, u32)>; 19];

fn load(request: u32, flags: u32, input: &[u8], tables: &mut Tables) -> u32 {
    let n = input.len();
    let mut tree = vec![0; 4 * n + 8];
    let mut pool = vec![0; n];
    let mut meta = vec![0; 5 * n + 32];
    let mut output = vec![0; 2 * n + 64];
    loop {
        let status = cp_catalogue_generate(
            request,
            flags,
            input,
            &mut tree,
            &mut pool,
            &mut meta,
            &mut output,
        )
        .unwrap();
        if status == 1 {
            output.resize(output.len() * 2, 0);
            continue;
        }
        if status != 0 {
            let detail = if status==5 {
                &pool[meta[0] as usize..(meta[0]+meta[1]) as usize]
            } else { &[][..] };
            output.resize(detail.len()+128,0);
            let n = cp_catalogue_diagnostic(status,detail,&mut output).unwrap();
            eprintln!("{}",std::str::from_utf8(&output[..n as usize]).unwrap());
            return status;
        }
        for row in meta[2..].chunks_exact(5).take(meta[0] as usize) {
            let at = row[1] as usize;
            let name = std::str::from_utf8(&output[at..at + row[2] as usize]).unwrap();
            tables[row[0] as usize].push((name.to_owned(), row[3], row[4]));
        }
        return 0;
    }
}

fn schemas(flags: u32) -> Tables {
    let root = std::path::PathBuf::from(std::env::var_os("RUST_TREE").unwrap());
    let mut tables = Tables::default();
    let mut stage = 0;
    let mut status = 0;
    loop {
        match cp_catalogue_build_step(stage, status).unwrap() {
            1 => {
                stage = 1;
                status = read(
                    stage,
                    flags,
                    root.join("plan/tables/format.json"),
                    &mut tables,
                );
            }
            2 => {
                stage = 2;
                status = read(
                    stage,
                    flags,
                    root.join("scene/tables/scene.json"),
                    &mut tables,
                );
            }
            3 => return tables,
            _ => panic!("schema request {stage} refused with status {status}"),
        }
    }
}

fn read(request: u32, flags: u32, path: std::path::PathBuf, tables: &mut Tables) -> u32 {
    match std::fs::read(&path) {
        Ok(input) => load(request, flags, &input, tables),
        Err(e) => {
            eprintln!("{}: {e}", path.display());
            255
        }
    }
}
fn main() {
    let mut args = std::env::args().skip(1);
    let flags = args.next().unwrap().parse::<u32>().unwrap();
    let tables = schemas(flags);
    let mut config = || args.next().unwrap().parse::<bool>().unwrap();
    let current = cp_catalogue_current(config(), config(), config()).unwrap();
    let rows = |g| {
        (0..cp_catalogue_count(g).unwrap()).filter_map(move |i| {
            let v = cp_catalogue_row(g, i, flags).unwrap();
            (v != u32::MAX).then(|| (word(g, i), v))
        })
    };
    if std::env::var_os("CP_CHECK_TABLES").is_some() {
        for g in [3u32, 4, 5, 11, 12, 13] {
            let baked = rows(g).collect::<Vec<_>>();
            assert_eq!(tables[g as usize].len(), baked.len(), "group {g}");
            for ((word, a, b), (name, value)) in tables[g as usize].iter().zip(baked) {
                assert_eq!(*word, name);
                if g == 3 || g == 11 {
                    assert_eq!(*a, value)
                }
                if g == 4 {
                    assert_eq!(*a | (*b << 16), value)
                }
            }
        }
        assert_eq!(tables[16][0].1 as u64, cp_catalogue_constant(1).unwrap());
        assert_eq!(tables[16][0].2 as u64, cp_catalogue_constant(2).unwrap());
        assert_eq!(tables[17][0].1 as u64, cp_catalogue_constant(5).unwrap());
    }
    let c = |i| cp_catalogue_constant(i).unwrap();
    println!("pub const TARGET:u32={flags};");
    println!("pub const KERNEL_DIGEST:u64={};", c(0));
    if let Some((raw, _, _)) = tables[18].first() {
        println!("pub const HEADING_LEVEL:[u32;2]={raw};");
    } else {
        println!("pub const HEADING_LEVEL:[u32;2]=[{},{}];",tables[16][0].1,tables[16][0].2);
    }
    println!("pub const FLAGS:[u16;2]=[{},{}];", c(3), c(4));
    println!("pub const VALUED:u32={};", tables[17][0].1);
    println!("pub const RANGE:[u16;3]=[{},{},{}];", c(6), c(7), c(8));
    println!(
        "pub const IMAGE_NODES:bool={};",
        cp_catalogue_images(flags).unwrap()
    );
    println!(
        "pub const CATALOGUE:&str={:?};",
        word(15, cp_catalogue_suffix(flags).unwrap())
    );
    println!("pub const VISIBILITY_ID:u16={};", c(9));
    for (i, n) in ["VISIBILITY_KEY", "ROOT_FONT_COMMAND", "ROOT_FONT_KEY"]
        .iter()
        .enumerate()
    {
        println!("pub const {n}:&str={:?};", word(15, i as u32));
    }
    println!(
        "pub const PAGE_TABLES:&[&str]=&{:?};",
        tables[11]
            .iter()
            .filter(|r| r.2 != 0)
            .map(|r| &r.0)
            .collect::<Vec<_>>()
    );
    println!(
        "pub const ROLES:&[(&str,u32)]=&{:?};",
        tables[3].iter().map(|(k, v, _)| (k, v)).collect::<Vec<_>>()
    );
    println!(
        "pub const STATES:&[(u16,u32,&str)]=&{:?};",
        tables[4]
            .iter()
            .map(|(w, id, bit)| (id, bit, w))
            .collect::<Vec<_>>()
    );
    for (i, name) in ["NODES", "PROPS", "STYLES"].iter().enumerate() {
        let r: Vec<_> = rows(i as u32).map(|(w, v)| (v, w)).collect();
        println!("pub const {name}:&[(u16,&str)]=&{r:?};");
    }
    for (g, name) in [
        (5, "KEYBOARDS"),
        (9, "UNREAD"),
        (11, "SECTIONS"),
        (12, "HEADERS"),
        (13, "FEATURES"),
        (15, "SPECIAL"),
    ] {
        println!(
            "pub const {name}:&[&str]=&{:?};",
            match g {
                5 | 11 | 12 | 13 => tables[g as usize]
                    .iter()
                    .map(|r| r.0.clone())
                    .collect::<Vec<_>>(),
                _ => rows(g).map(|r| r.0).collect::<Vec<_>>(),
            }
        );
    }
    for (g, name) in [(6, "SUPPORT"), (7, "LIST_SUPPORT")] {
        println!("pub const {name}:&[(&str,crate::support::Lower)]=&[");
        for (k, v) in rows(g) {
            println!("({k:?},crate::support::decode({v})),");
        }
        println!("];");
    }
    // Raw indices are stable across target selection.
    println!(
        "pub const KEYS:&[&str]=&{:?};",
        (0..cp_catalogue_count(6).unwrap())
            .map(|i| word(6, i))
            .collect::<Vec<_>>()
    );
    println!(
        "pub const PLAIN_TEXT_NONE:u32={};",
        cp_catalogue_unread_mask(true).unwrap()
    );
    println!(
        "pub const UNREAD_ROWS:u32={};",
        cp_catalogue_unread_mask(false).unwrap()
    );
    println!("pub const GUARD_CALLS:&[(u16,exact_plan::Stdlib)]=&[");
    for (k, v) in rows(10) {
        println!("({v},exact_plan::Stdlib::{k}),");
    }
    println!("];");
    println!("impl AdmissionHost {{pub const CURRENT:Self=[Self::Portable,Self::UIKit,Self::AppKit,Self::AndroidCanvas][{}];}}",current);
}
