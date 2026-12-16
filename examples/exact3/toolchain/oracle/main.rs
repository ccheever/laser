mod bridge;
mod directories;
mod generated;
mod loan;
mod unicode;
use exact_toolchain::component_entry;
use std::{fs, path::Path};
include!("mode_reference.rs");
use exact_toolchain::{payload, Result, Target};
use exact_toolchain::{Component, Refusal};
use serde_json::json;
use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

#[allow(dead_code)]
mod fixtures {
    include!("fixtures.rs");
    pub fn cases(mut emit: impl FnMut(u32, &str, &[u8])) {
        let arm = 0x0100_000c;
        let good = build_macho64(arm, Some(2));
        for (platform, signed) in [
            (Some(2), false),
            (Some(7), false),
            (None, false),
            (Some(2), true),
            (Some(7), true),
        ] {
            let image = build_macho64_with_sig(arm, platform, signed);
            for kind in [8, 9] {
                emit(kind, "Hello.app/Hello", &image);
            }
        }
        for platform in [1, 2, 7] {
            emit(6, "libexact.o", &build_macho64(arm, Some(platform)));
        }
        emit(6, "libexact.o", &build_macho64(0x0100_0007, Some(2)));
        for len in [0, 1, 31, 32, 55, 56] {
            emit(8, "x", &good[..len]);
        }
        for (at, value) in [
            (0, 0u32),
            (16, 2),
            (20, u32::MAX),
            (32, 0x24),
            (32, 0x1d),
            (36, 7),
            (36, 8),
            (36, 11),
            (36, 12),
            (36, 25),
        ] {
            let mut b = good.clone();
            b[at..at + 4].copy_from_slice(&value.to_le_bytes());
            emit(8, "abc", &b);
            emit(2, "bin/exact", &b);
        }
        let mut be = good.clone();
        for word in be.chunks_exact_mut(4) {
            word.reverse()
        }
        emit(8, "ø", &be);
        let bad = build_macho64(0x0100_0007, Some(2));
        emit(7, "libexact.a", &build_bsd_archive(&[("unit.o", &bad)]));
        let ar = build_bsd_archive(&[
            ("__.SYMDEF SORTED", &[0; 8]),
            ("very_long_rust_codegen_unit.rcgu.o", &good),
        ]);
        emit(7, "libexact.a", &ar);
        emit(6, "archive", &ar);
        let mut java = vec![0; 64];
        java[..8].copy_from_slice(&[202, 254, 186, 190, 0, 0, 0, 61]);
        emit(6, "fake.dylib", &java);
        for magic in [0xcafebabeu32, 0xbebafeca, 0xcafebabf, 0xbfbafeca] {
            let le = matches!(magic, 0xbebafeca | 0xbfbafeca);
            let wide = matches!(magic, 0xcafebabf | 0xbfbafeca);
            let word = |v: u32| if le { v.to_le_bytes() } else { v.to_be_bytes() };
            let head = if wide { 40 } else { 28 };
            for body in [&good, &ar] {
                let mut b = vec![0; head];
                b[..4].copy_from_slice(&magic.to_be_bytes());
                b[4..8].copy_from_slice(&word(1));
                b[8..12].copy_from_slice(&word(arm));
                let lo = if wide && !le { 4 } else { 0 };
                let size = if wide { 24 } else { 20 };
                b[16 + lo..20 + lo].copy_from_slice(&word(head as u32));
                b[size + lo..size + 4 + lo].copy_from_slice(&word(body.len() as u32));
                b.extend_from_slice(body);
                for k in [2, 6, 7, 8, 9] {
                    emit(k, "fat", &b)
                }
                for n in [4, 7, 8, head - 1, head, b.len() - 1] {
                    emit(7, "fat", &b[..n])
                }
                for (at, x) in [
                    (4, 0),
                    (4, 64),
                    (4, 65),
                    (8, 0),
                    (16 + lo, head as u32 - 1),
                    (size + lo, u32::MAX),
                ] {
                    let mut v = b.clone();
                    v[at..at + 4].copy_from_slice(&word(x));
                    emit(7, "fat", &v);
                }
            }
        }
        for name in ["__.SYMDEF", "/", "//", "/SYM64/", "__.SYMDEF SORTED", "x"] {
            emit(7, "ar", &build_bsd_archive(&[(name, &[1])]));
        }
        let single = build_bsd_archive(&[("a", &good)]);
        for n in [8, 9, 67, 68, single.len() - 1] {
            emit(7, "ar", &single[..n])
        }
        for (at, bytes) in [
            (8, b"\xff".as_slice()),
            (56, b"\xff"),
            (56, b"\"1"),
            (56, b"1\x01"),
            (56, b"\0"),
            (56, b"9999999999"),
            (56, b"+56"),
            (8, b"#1/100"),
            (8, b"#1/x"),
            (8, b"#1/1"),
            (66, b"x"),
            (67, b"x"),
        ] {
            let mut b = single.clone();
            b[at..at + bytes.len()].copy_from_slice(bytes);
            emit(7, "ar", &b);
        }
        let mut odd = build_bsd_archive(&[("/", &[1]), ("a", &good)]);
        emit(7, "ar", &odd);
        odd[69] = 42;
        emit(7, "ar", &odd);
        let (pe, dll) = images();
        for x in [&pe, &dll] {
            for length in [0, 1, 2, 63, 64, 87, 88, 199, 200, 239, 240, 511, 1023, 1024] {
                emit(3, "bin/exact.exe", &x[..length]);
            }
            emit(4, "bin/runtime.dll", x);
        }
        emit(3, "bin/exact.exe", b"not PE");
        for (at, value) in [
            (60, 63u32),
            (60, u32::MAX),
            (64, 0),
            (68, 0xaa64),
            (86, 0),
            (88, 0x10b),
            (104, 0),
            (196, 1),
            (70, 0),
            (70, 97),
            (84, 111),
            (84, 1024),
            (104, 0xfff),
            (104, 0x11ff),
            (104, 0x1200),
            (216, 0),
            (220, 0),
            (220, u32::MAX),
            (236, 0),
        ] {
            let mut b = pe;
            let n = if [68, 70, 84, 86, 88].contains(&at) {
                2
            } else {
                4
            };
            b[at..at + n].copy_from_slice(&value.to_le_bytes()[..n]);
            emit(3, "bin/exact.exe", &b);
        }
        let android = build_elf64(3, 183, 16384, true, &["libc.so"], None, None);
        let linux = build_elf64(
            3,
            62,
            4096,
            true,
            &["libc.so.6"],
            None,
            Some("$ORIGIN/../lib:/usr/lib"),
        );
        emit(0, "bin/exact", &linux);
        for run in [
            "/tmp/build/target/release",
            "/lib:/lib64:/usr/lib:/usr/lib64:$ORIGIN:$ORIGIN/::",
            ":/û:/lib",
            "$ORIGINx",
            "",
            ":",
        ] {
            emit(
                0,
                "bin/exact",
                &build_elf64(3, 62, 4096, true, &["libc.so.6"], None, Some(run)),
            );
        }
        emit(
            0,
            "bin/exact",
            &build_elf64(3, 62, 4096, true, &["libc.so.6"], Some("$ORIGIN"), None),
        );
        emit(
            5,
            "libexact.so",
            &build_elf64(
                3,
                183,
                16384,
                true,
                &["libc.so", "libnativewindow.so"],
                None,
                None,
            ),
        );
        emit(
            5,
            "libexact.so",
            &build_elf64(3, 183, 16384, true, &["libc.so", "libfoo.so"], None, None),
        );
        emit(
            5,
            "libexact.so",
            &build_elf64(3, 183, 16384, true, &["libc.so"], None, Some("$ORIGIN")),
        );
        emit(
            5,
            "libexact.so",
            &build_elf64(3, 183, 16384, true, &["libc.so"], Some("/usr/lib"), None),
        );
        for name in [
            "c",
            "m",
            "dl",
            "log",
            "android",
            "vulkan",
            "GLESv2",
            "GLESv3",
            "EGL",
            "OpenSLES",
            "aaudio",
            "mediandk",
            "jnigraphics",
            "z",
            "camera2ndk",
            "nativewindow",
            "other",
        ] {
            emit(
                5,
                "lib.so",
                &build_elf64(3, 183, 16384, true, &[&format!("lib{name}.so")], None, None),
            );
        }
        for alignment in [
            0,
            1,
            2,
            3,
            4096,
            16383,
            16384,
            24576,
            32768,
            1 << 63,
            u64::MAX,
        ] {
            let b = build_elf64(3, 183, alignment, true, &["libc.so"], None, None);
            emit(5, "libexact.so", &b);
            emit(1, "bin/exact", &b);
        }
        for typ in [1, 2, 3, 4] {
            for dynamic in [false, true] {
                let b = build_elf64(typ, 183, 16384, dynamic, &[], None, None);
                emit(5, "libexact.so", &b);
                emit(1, "bin/exact", &b);
            }
        }
        for n in [0, 7, 63, 64, 175, 176, android.len() - 1] {
            emit(5, "lib.so", &android[..n])
        }
        let dy = u64::from_le_bytes(android[128..136].try_into().unwrap()) as usize;
        for (at, v, width) in [
            (0, 0u64, 1),
            (18, 62, 2),
            (20, 0, 4),
            (32, u64::MAX, 8),
            (54, 55, 2),
            (56, 0, 2),
            (56, 65535, 2),
            (64, 0, 4),
            (72, 1, 8),
            (80, u64::MAX, 8),
            (80, 4096, 8),
            (96, u64::MAX, 8),
            (104, 1, 8),
            (120, 0, 4),
            (128, u64::MAX, 8),
            (152, 0, 8),
            (152, 15, 8),
            (152, 17, 8),
            (152, 16, 8),
            (177, 255, 1),
            (dy + 8, 10, 8),
            (dy + 8, 9, 8),
            (dy + 8, u64::MAX, 8),
            (dy + 16, 4, 8),
            (dy + 24, u64::MAX, 8),
            (dy + 32, 11, 8),
            (dy + 40, u64::MAX, 8),
            (dy + 40, 8, 8),
            (dy + 48, 1, 8),
            (dy, 15, 8),
            (dy, 0, 8),
        ] {
            let mut b = android.clone();
            b[at..at + width].copy_from_slice(&v.to_le_bytes()[..width]);
            emit(5, "libhello.so", &b);
        }
        let mut dup = android.clone();
        dup[64..120].copy_from_slice(&android[120..176]);
        emit(1, "bin/exact", &dup);
        let mut earlier = build_elf64(3, 183, 16384, true, &["no.so", "x"], None, Some("/bad"));
        earlier[183] = 255;
        emit(5, "lib.so", &earlier);
        let mut seed2 = 0x41e7233u32;
        for i in 0..64 {
            seed2 = seed2.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut b = if i % 2 == 0 {
                android.clone()
            } else {
                linux.clone()
            };
            let at = seed2 as usize % b.len();
            b[at] ^= 1 << ((seed2 >> 17) & 7);
            emit(if i % 2 == 0 { 5 } else { 0 }, "random", &b);
        }
        let mut seed = 0x50ef68a5u32;
        for i in 0..32 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let mut b = good.clone();
            b[seed as usize % good.len()] ^= 1 << ((seed >> 17) & 7);
            emit([2, 6, 8, 9][i % 4], "random", &b);
        }
    }
    pub fn directories() {
        let (pe, dll) = images();
        super::directories::emit(
            &bench_input(),
            &build_macho64(0x0100000c, Some(7)),
            &build_elf64(3, 183, 16384, true, &["libc.so"], None, None),
            &pe,
            &dll,
        );
    }

    pub fn bench_input() -> Vec<u8> {
        build_macho64(0x0100_000c, Some(2))
    }
}

fn reference(kind: u32, path: &str, b: &[u8]) -> Result<()> {
    match kind {
        0..=3 => payload::verify_host_executable(b, Target::ALL[kind as usize].tag(), path),
        4 => {
            let root = std::env::temp_dir().join(format!("dll-{}", std::process::id()));
            std::fs::create_dir_all(root.join("bin")).unwrap();
            std::fs::write(root.join(path), b).unwrap();
            let result = payload::verify_directory(
                exact_toolchain::Component::Core,
                &root,
                Target::WindowsX64.tag(),
                true,
            );
            std::fs::remove_dir_all(root).unwrap();
            result
        }
        5 => payload::verify_android_so(b, path),
        6 | 7 => payload::verify_ios_binary(b, path, kind == 7),
        8 | 9 => payload::verify_ios_unsigned_binary(b, path, kind == 9),
        _ => unreachable!(),
    }
}

fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        if mode == "loan" {
            loan::compare();
            return;
        }
        if mode == "unicode" {
            unicode::compare();
            return;
        }
        if mode == "generated" {
            generated::run();
            return;
        }
        if mode == "host" {
            directories::host();
            return;
        }
        if mode == "bridge" {
            // Replay every binary through the public Rust interface, including
            // DLLs reached only by asking the directory verifier.
            fixtures::cases(|kind, path, b| {
                let result = match kind {
                    0..=3 => {
                        bridge::verify_host_executable(b, Target::ALL[kind as usize].tag(), path)
                    }
                    4 => {
                        let root =
                            std::env::temp_dir().join(format!("bridge-dll-{}", std::process::id()));
                        std::fs::create_dir_all(root.join("bin")).unwrap();
                        std::fs::write(root.join(path), b).unwrap();
                        let result = bridge::verify_directory(
                            Component::Core,
                            &root,
                            Target::WindowsX64.tag(),
                            true,
                        );
                        std::fs::remove_dir_all(root).unwrap();
                        result
                    }
                    5 => bridge::verify_android_so(b, path),
                    6 | 7 => bridge::verify_ios_binary(b, path, kind == 7),
                    8 | 9 => bridge::verify_ios_unsigned_binary(b, path, kind == 9),
                    _ => unreachable!(),
                };
                let result = result.err().map(|e| (e.code, e.reason, e.remedy));
                let hex = b.iter().map(|x| format!("{x:02x}")).collect::<String>();
                println!("{}", json!([kind, path, hex, result]));
            });
            return;
        }
        if mode == "directories" {
            fixtures::directories();
            return;
        }
        let b = fixtures::bench_input();
        let now = Instant::now();
        for _ in 0..500_000 {
            if mode == "rust" {
                black_box(reference(black_box(8), "app", black_box(&b))).unwrap();
            } else {
                assert_eq!(
                    xtc::xtc_check(black_box(8), black_box(&b), b"app", &mut []).unwrap(),
                    0
                );
            }
        }
        println!("{}", now.elapsed().as_nanos());
        return;
    }
    fixtures::cases(|kind, path, b| {
        let mut hex = String::new();
        for v in b {
            write!(&mut hex, "{v:02x}").unwrap()
        }
        let result = reference(kind, path, b)
            .err()
            .map(|e| (e.code, e.reason, e.remedy));
        println!("{}", json!([kind, path, hex, result]));
    });
}

#[allow(unused_imports)]
mod xtc;
