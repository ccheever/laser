#![allow(dead_code)]
extern crate self as exact_cli;
extern crate self as exact_static_web;
use std::path::PathBuf;
pub struct Build {
    pub app: PathBuf,
    pub out: PathBuf,
    pub development: bool,
    pub fragment: Option<String>,
}
pub mod route_embed {
    pub enum HistoryMode {
        Document,
        Memory,
        Hash,
    }
}
pub struct EmbedBuild {
    pub history: route_embed::HistoryMode,
    pub custom_element: Option<String>,
}
pub mod launch_abi {
    include!("abi/manual.rs");
    pub fn line(args: &[String]) -> Vec<u8> {
        let mut b = vec![0; 8 + 4 * args.len()];
        b[0..4].copy_from_slice(&(args.len() as u32 + 1).to_le_bytes());
        for (i, w) in std::iter::once("exact")
            .chain(args.iter().map(|s| s.as_str()))
            .enumerate()
        {
            if i > 0 {
                b.push(32)
            }
            let at = b.len() as u32;
            b[4 + 4 * i..8 + 4 * i].copy_from_slice(&at.to_le_bytes());
            b.extend(w.as_bytes());
        }
        b
    }
}
fn blob(b: &mut Vec<u8>, s: &[u8]) {
    b.extend((s.len() as u32).to_le_bytes());
    b.extend(s);
}
macro_rules! reader {
    ($name:ident,$src:literal) => {
        mod $name {
            include!($src);
            use super::blob;
            pub fn evaluate(words: &[String]) -> Vec<u8> {
                let mut b = Vec::new();
                match parse(words) {
                    Err(s) => {
                        b.push(0);
                        b.extend(s.as_bytes())
                    }
                    Ok(o) => {
                        b.extend([1, o.build.development as u8, o.agent_manifest as u8]);
                        b.push(o.embed.as_ref().map_or(0, |x| match x.history {
                            crate::route_embed::HistoryMode::Document => 1,
                            crate::route_embed::HistoryMode::Memory => 2,
                            crate::route_embed::HistoryMode::Hash => 3,
                        }));
                        let path = |s: PathBuf| s.into_os_string().into_string().unwrap();
                        for x in [
                            Some(path(o.build.app)),
                            Some(path(o.build.out)),
                            o.build.fragment,
                            o.previous.map(path),
                            o.embed.and_then(|e| e.custom_element),
                        ] {
                            if let Some(s) = x {
                                b.push(1);
                                blob(&mut b, s.as_bytes())
                            } else {
                                b.push(0)
                            }
                        }
                    }
                }
                b
            }
        }
    };
}
reader!(stock, "web_stock.rs");
reader!(adapter, "web.rs");
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        let args: Vec<String> = [
            "build",
            "app",
            "--out",
            "dist",
            "--embed",
            "--element",
            "x-name",
            "--history",
            "memory",
            "--dev",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        let run = if mode == "rust" {
            stock::evaluate
        } else {
            adapter::evaluate
        };
        let now = std::time::Instant::now();
        for _ in 0..5000 {
            std::hint::black_box(run(std::hint::black_box(&args)));
        }
        println!("{}", now.elapsed().as_nanos());
        return;
    }
    let mut data = Vec::new();
    let mut n = 0;
    let mut test = |words: Vec<&str>, record: bool| {
        let args = words.iter().map(|v| v.to_string()).collect::<Vec<_>>();
        let expected = stock::evaluate(&args);
        assert_eq!(expected, adapter::evaluate(&args), "{words:?}");
        if record {
            blob(&mut data, &launch_abi::line(&args));
            blob(&mut data, &expected);
        }
        n += 1;
    };
    test(vec![], true);
    test(vec!["build"], true);
    test(vec!["build", "-a"], true);
    test(vec!["bad", "--closure", "--json"], true);
    for tail in [
        "",
        "--out dir",
        "--out dir --dev --json --closure",
        "--agent-manifest --out dir --previous old",
        "--out dir --fragment root",
        "--out dir --embed",
        "--out dir --embed --history hash --element x",
        "--out dir --embed --history memory",
        "--out dir --history document --embed",
        "--out dir --history document",
        "--out dir --history memory",
        "--out dir --history hash",
        "--history wrong",
        "--history 🦀",
        "--history \u{301}",
        "--element x",
        "--embed --fragment x",
        "--agent-manifest --fragment x",
        "--embed --agent-manifest",
        "--fragment x --embed --agent-manifest",
        "--dev --dev",
        "--json --json",
        "--closure --closure",
        "--agent-manifest --agent-manifest",
        "--embed --embed",
        "--unknown",
        "--out",
        "--out -",
        "--out --json",
        "--out d --out e",
        "--history a --history b",
        "--element a --element b",
        "--fragment a --fragment b",
        "--previous a --previous b",
        "--out d --out --json",
    ] {
        test(
            ["build", "app"]
                .into_iter()
                .chain(tail.split_whitespace())
                .collect(),
            true,
        );
    }
    test(
        vec!["build", "", "--out", "", "--previous", "", "--fragment", ""],
        true,
    );
    test(vec!["build", "a", "--history", "a\n\"\\\u{0}\t"], true);
    let choices = [
        "--dev",
        "--fragment",
        "--out",
        "--agent-manifest",
        "--embed",
        "--element",
        "--previous",
        "--history",
        "--json",
        "--closure",
        "",
        "d",
        "x",
        "hash",
        "memory",
        "document",
        "🦀",
        "\u{301}",
        "---",
        "-",
    ];
    let mut seed = 4281u32;
    for j in 0..100000 {
        let mut v = vec!["build", "app"];
        if j % 2 == 1 {
            v.extend(["--out", "d"])
        }
        for _ in 0..j % 11 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            v.push(choices[(seed >> 16) as usize % choices.len()]);
        }
        test(v, false);
    }
    std::fs::write("web.bin", data).unwrap();
    println!("{n}");
}
