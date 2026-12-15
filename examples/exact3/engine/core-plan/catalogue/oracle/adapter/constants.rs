// Marshal the pinned K tables into Rust constants for the unmodified consumers.
#![allow(dead_code, unused_imports)]
include!("abi/catalogue.rs");
fn word(g: u32, i: u32) -> String {
    let mut dst = [0; 128];
    let n = cp_catalogue_word(g, i, &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
fn main() {
    let mut args = std::env::args().skip(1);
    let flags = args.next().unwrap().parse::<u32>().unwrap();
    let mut config = || args.next().unwrap().parse::<bool>().unwrap();
    let current = cp_catalogue_current(config(), config(), config()).unwrap();
    let rows = |g| {
        (0..cp_catalogue_count(g).unwrap()).filter_map(move |i| {
            let v = cp_catalogue_row(g, i, flags).unwrap();
            (v != u32::MAX).then(|| (word(g, i), v))
        })
    };
    let c = |i| cp_catalogue_constant(i).unwrap();
    println!("pub const TARGET:u32={flags};");
    println!("pub const KERNEL_DIGEST:u64={};", c(0));
    println!("pub const HEADING_LEVEL:[u32;2]=[{},{}];", c(1), c(2));
    println!("pub const FLAGS:[u16;2]=[{},{}];", c(3), c(4));
    println!("pub const VALUED:u32={};", c(5));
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
    println!("pub const PAGE_TABLES:&[&str]=&[{:?}];", word(15, 3));
    println!(
        "pub const ROLES:&[(&str,u32)]=&{:?};",
        rows(3).collect::<Vec<_>>()
    );
    println!(
        "pub const STATES:&[(u16,u32,&str)]=&{:?};",
        rows(4)
            .map(|(w, v)| (v & 65535, v >> 16, w))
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
            rows(g).map(|r| r.0).collect::<Vec<_>>()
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
