use super::*;
use crate::{strings, Result};
use std::{
    cell::RefCell,
    ffi::{OsStr, OsString},
    os::unix::{ffi::OsStrExt, process::ExitStatusExt},
    path::{Path, PathBuf},
};
mod raster {
    include!("raster.in");
}
mod sdui {
    include!("sdui.in");
}
thread_local! {
    static COMMAND: RefCell<Vec<Vec<u8>>>=RefCell::new(Vec::new());
    static INPUT: RefCell<(Vec<u8>,Option<OsString>,u32)>=RefCell::new(Default::default());
}
fn manifest_reply(_: PathBuf) -> std::io::Result<String> {
    INPUT.with(|r| String::from_utf8(r.borrow().0.clone()).map_err(std::io::Error::other))
}
fn env_reply(_: &str) -> Option<OsString> {
    INPUT.with(|r| r.borrow().1.clone())
}
struct MockCommand;
impl MockCommand {
    fn new(program: &str) -> Self {
        COMMAND.with(|args| *args.borrow_mut() = vec![program.as_bytes().to_vec()]);
        Self
    }
    fn args(&mut self, argv: [&str; 13]) -> &mut Self {
        COMMAND.with(|args| {
            args.borrow_mut()
                .extend(argv.map(|v| v.as_bytes().to_vec()))
        });
        self
    }
    fn env(&mut self, key: &str, value: PathBuf) -> &mut Self {
        assert_eq!(key.as_bytes(), k::host_key(4).as_encoded_bytes());
        COMMAND.with(|args| {
            args.borrow_mut()
                .insert(1, value.as_os_str().as_encoded_bytes().to_vec())
        });
        self
    }
    fn stderr(&mut self, _: std::process::Stdio) -> &mut Self {
        self
    }
    fn output(&self) -> std::io::Result<std::process::Output> {
        INPUT.with(|r| {
            let x = r.borrow();
            if x.2 == 1 {
                return Err(std::io::Error::other("fixture"));
            }
            Ok(std::process::Output {
                stdout: x.0.clone(),
                stderr: vec![],
                status: std::process::ExitStatus::from_raw(if x.2 == 0 { 0 } else { 256 }),
            })
        })
    }
}

fn damage(mut b: Vec<u8>, i: usize, seed: usize) -> Vec<u8> {
    let k = seed % b.len();
    match i % 16 {
        0 | 1 => b[k] = (i / 16) as u8,
        2 => b.truncate(k),
        3 => b.insert(k, 0xff),
        4 => b.insert(k, (i / 16 % 32) as u8),
        5 => b.extend_from_slice(b"\r\n\x00"),
        _ => {}
    }
    b
}
#[test]
fn swift_study_generated() {
    let n: usize = std::env::var("SWIFT_N").unwrap().parse().unwrap();
    let mut seed = 0x75e39c2f_u64;
    let mut count = std::collections::BTreeMap::new();
    let mut plan=contract::compile("routes nav\n  home \"/\" Home\n    detail \"/detail\" Detail\n  notfound NotFound\ncomponent App\n  view\n    column\n      outlet\ncomponent Home\n  view\n    text \"Home\"\ncomponent Detail\n  view\n    text \"Detail\"\ncomponent NotFound\n  view\n    text \"404\"\n").unwrap();
    let id = plan.strings.len();
    plan.strings.push("");
    plan.routes[0].detents.0 = id as u32;
    let mut scratch = vec![0; 2000000];
    let mut dst = vec![0; 2000000];
    let mut text = vec![0; 2000000];
    let mut rust = String::new();
    for i in 0..n {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let r = (seed >> 18) as usize;
        let bit = |b: usize| (r >> b) & 1 != 0;
        macro_rules! check {
            ($name:ident,$actual:expr,$expected:expr,$input:expr) => {{
                let actual = $actual;
                let expected = $expected;
                if actual != expected {
                    panic!(
                        "{} i={i} seed={seed} input={:?} K={actual:?} Rust={expected:?}",
                        stringify!($name),
                        $input
                    )
                }
                *count.entry(stringify!($name)).or_insert(0usize) += 1;
            }};
        }
        let wide = if i % 65536 == 0 {
            "w".repeat(65536)
        } else {
            String::new()
        };
        let depth = if i % 31 == 0 { 123 + r % 9 } else { r % 6 };
        let val = [
            "true",
            "null",
            "0",
            "-1.25e42",
            "1e999",
            "false",
            "01",
            r#""\uD800""#,
            r#""\uD834\uDD1E""#,
        ][(r >> 4) % 9];
        let nest = format!("{}{val}{}", "[".repeat(depth), "]".repeat(depth));
        let apple = if bit(5) {
            r#""app\u006ce""#
        } else {
            r#""apple""#
        };
        let duplicate = if bit(6) { r#","apple":[] "# } else { "" };
        let spec = format!(
            r#"{{"id":"{wide}{seed}","nested":{nest},"apple":0,{apple}:{{"workerEngine":0,"workerEngine":{},"rowRaster":{}}}{duplicate}}}"#,
            bit(3),
            bit(1)
        );
        let manifest = damage(spec.into_bytes(), i, r);
        let env = if r % 7 == 0 {
            Some(OsStr::from_bytes(&[(i / 7) as u8]).to_os_string())
        } else {
            None
        };
        INPUT.with(|x| *x.borrow_mut() = (manifest.clone(), env.clone(), 0));
        let (stage, data) = match &env {
            Some(v) => (1, v.as_encoded_bytes()),
            None => (2, manifest.as_slice()),
        };
        let reports = r % 17 != 0;
        let (dev, sim) = (bit(20), bit(25));
        let dir = Path::new(".");
        check!(
            row_raster_enabled,
            k::at_row_raster_enabled(reports, dev, sim, stage, true, data).unwrap() != 0,
            raster::row_raster_enabled(reports, dev, sim, dir),
            (&manifest, &env)
        );
        let field = r % 29 == 0;
        check!(
            worker_engine_enabled,
            k::at_worker_engine_enabled(
                reports,
                bit(7),
                bit(9),
                true,
                true,
                false,
                false,
                field,
                false,
                false,
                false,
                dev,
                sim,
                stage,
                true,
                data
            )
            .unwrap()
                != 0,
            raster::worker_engine_enabled(
                reports,
                bit(7),
                bit(9),
                true,
                true,
                false,
                false,
                field,
                false,
                false,
                false,
                dev,
                sim,
                dir
            ),
            (&manifest, &env)
        );
        let file = [
            ".a",
            "a.a",
            "a.a/.",
            "a.a/..",
            "a.a/",
            "/x/.a",
            "..a",
            "x\\u002ea",
            "x.rs",
            "y.a",
            "a.a//./.",
            "name.a\\n",
        ][r % 12];
        let reason = if bit(4) {
            r#""reason":"compiler-artifact""#
        } else {
            r#""reason":0,"reas\u006fn":"compiler-artifact""#
        };
        let target = r#""target":{"name":"exact_sdui_host"}"#;
        let files = format!(r#""filenames":[1,null,"{file}","{wide}{seed}.a"]"#);
        let fields = if bit(8) {
            format!("{files},{target},{reason}")
        } else {
            format!("{reason},{target},{files}")
        };
        let extra = if r % 8 == 0 {
            r#","filenames":null"#
        } else {
            ""
        };
        let line = format!(r#"{{{fields},"other":{nest}{extra}}}"#);
        let mut msg = damage(line.into_bytes(), i, r);
        if bit(22) {
            msg.extend_from_slice(
                format!("\r\n{{{reason},{target},\"filenames\":[\"last{seed}.a\"]}}\n").as_bytes(),
            );
        }
        let status = match r % 31 {
            0 => 1,
            1 => 2,
            _ => 0,
        };
        INPUT.with(|x| *x.borrow_mut() = (msg.clone(), None, status));
        let target = if sim {
            "aarch64-apple-ios-sim"
        } else {
            "aarch64-apple-ios"
        };
        let reply = if status == 1 {
            b"fixture".as_slice()
        } else {
            &msg
        };
        let mut args = vec![];
        let original = sdui::link_if_selected(dir, true, sim, dir, &mut args)
            .map(|_| args)
            .map_err(|e| e.to_string());
        let (bad, out) = k::publish(|d| {
            k::at_sdui_result(
                status,
                target.as_bytes(),
                reply,
                true,
                &mut text,
                &mut scratch,
                d,
            )
        });
        let answer = if bad {
            Err(k::text(&out))
        } else {
            Ok(k::frames(&out).into_iter().map(k::text).collect::<Vec<_>>())
        };
        check!(link_if_selected, answer, original, &msg);
        let original = sdui::build_archive(dir, target, dir).map_err(|e| e.to_string());
        let (bad, out) = k::publish(|d| {
            k::at_sdui_result(
                status,
                target.as_bytes(),
                reply,
                false,
                &mut text,
                &mut scratch,
                d,
            )
        });
        check!(
            build_archive,
            if bad {
                Err(k::text(&out))
            } else {
                Ok(k::path(k::frames(&out)[0]))
            },
            original,
            &msg
        );
        let messages = String::from_utf8_lossy(&msg);
        let expected = super::super::core_product::artifact_archive(&messages, "exact_sdui_host")
            .ok_or_else(|| "Cargo did not report the pkg archive".to_owned());
        let (bad, out) = k::publish(|d| {
            k::at_swift_archive_result(
                messages.as_bytes(),
                b"exact_sdui_host",
                b"pkg",
                &mut scratch,
                d,
            )
        });
        check!(
            optional_feature_session_archive,
            if bad {
                Err(k::text(&out))
            } else {
                Ok(k::path(&out))
            },
            expected,
            &msg
        );
        let mut raw = format!("{wide}{seed}/").into_bytes();
        if bit(2) {
            raw.push(i as u8);
        }
        if i % 1024 == 1 {
            raw.clear();
        }
        let root = Path::new(OsStr::from_bytes(&raw));
        let _ = sdui::build_archive(root, target, root);
        let command = k::bytes(|d| k::at_sdui_command(&raw, target.as_bytes(), &raw, d));
        check!(
            sdui_command,
            k::frames(&command),
            COMMAND.with(|args| args.take()),
            &raw
        );
        let (mut hdr, mut paths) = (String::new(), Vec::new());
        sdui::attach(root, reports, &mut hdr, &mut paths);
        let output = k::bytes(|d| k::at_sdui_attach(&raw, reports, d));
        let (mut a, mut b) = (String::new(), Vec::new());
        k::attach(&output, &mut a, &mut b);
        check!(attach, (a, b), (hdr, paths), &raw);
        let bytes = k::bytes(|d| k::at_sdui_attach(&raw, true, d));
        let frames = k::frames(&bytes);
        check!(
            bridge_include,
            k::text(frames[0]),
            sdui::bridge_include(root),
            &raw
        );
        check!(
            swift_source,
            k::path(frames[1]),
            sdui::swift_source(root),
            &raw
        );
        check!(
            tree_view_swift_source,
            k::path(frames[2]),
            sdui::tree_view_swift_source(root),
            &raw
        );
        INPUT.with(|x| *x.borrow_mut() = (manifest.clone(), env.clone(), 0));
        for bridges in [true, false] {
            let (gestures, pan) = (bridges && bit(8), bridges && bit(16));
            let mut h = String::new();
            let mut paths = Vec::new();
            let expected = if bridges {
                raster::attach_optional_bridges(
                    dir,
                    (gestures, pan, reports, dev, sim),
                    root,
                    &mut h,
                    &mut paths,
                )
            } else {
                (
                    false,
                    raster::attach_row_raster_sources(reports, dev, sim, dir, root, &mut paths),
                )
            };
            let reply = k::bytes(|d| {
                k::at_swift_row_job(
                    &raw, gestures, pan, expected.0, reports, dev, sim, stage, true, data, d,
                )
            });
            let (mut a, mut b) = (String::new(), Vec::new());
            k::attach(&reply[1..], &mut a, &mut b);
            let actual = ((reply[0] & 4 != 0, reply[0] & 1 != 0), a, b);
            if bridges {
                check!(
                    attach_optional_bridges,
                    actual,
                    (expected, h, paths),
                    (&raw, &manifest)
                );
            } else {
                check!(
                    attach_row_raster_sources,
                    actual,
                    (expected, h, paths),
                    (&raw, &manifest)
                );
            }
        }
        let word = String::from_utf8_lossy(&raw);
        let prefix = ["vectors", "admission", "native", "typography", ""][r % 5];
        let catalogue = format!("{prefix}{word}{}", if bit(11) { "-images" } else { "" });
        let piece = ["session", "image_reports", "foo__bar", &word][r % 4];
        check!(
            optional_feature_archive_args,
            probe_optional_feature_archive_args(
                &word,
                &catalogue,
                piece,
                bit(3),
                !bit(3) || bit(6)
            ),
            optional_feature_archive_args(&word, &catalogue, piece, bit(3), !bit(3) || bit(6)),
            &catalogue
        );
        check!(
            create_app_session,
            probe_create_app_session(&word, &catalogue, dev),
            create_app_session(&word, &catalogue, dev),
            &word
        );
        let special = [
            "-0.0",
            "0",
            "inf",
            "-inf",
            "NaN",
            "5e-324",
            "5e-324%",
            "1e-4",
            "100%",
            "100.1%",
            "medium",
            "large",
            "fit-content",
            "",
            ",",
            "\u{b}",
        ];
        let number = if i % 3 == 0 {
            special[(i / 3) % special.len()].to_string()
        } else {
            format!(
                "{}.{}e{}{}",
                r % 100,
                r % 10001,
                ((r >> 11) % 641) as i64 - 324,
                if bit(10) { "%" } else { "" }
            )
        };
        let numeric = number.strip_suffix('%').unwrap_or(&number);
        let mut bits = [0u64];
        let valid = k::base_float(numeric.as_bytes(), false, &mut bits).unwrap() == 0;
        check!(
            detent_bits,
            valid.then_some(bits[0]),
            numeric.parse::<f64>().ok().map(f64::to_bits),
            numeric
        );
        let words = format!("\u{2000}{number},\t{word}\r\n\u{a0}");
        plan.strings.set(id, &words);
        let mut original = SwiftHooks {
            resident: sim,
            ..Default::default()
        };
        let mut hook = SwiftHooks {
            resident: sim,
            ..Default::default()
        };
        original.configure_window_hosts(&plan, true, true, bit(6), dev, bit(4));
        hook.probe_configure_window_hosts(&plan, true, true, bit(6), dev, bit(4));
        let values = |h: &SwiftHooks| {
            (
                h.window_host,
                h.keyboard_geometry,
                h.in_app_abi,
                h.in_app_styled,
                h.route_split,
                h.modal_sheets,
                h.window_split_acceptance,
                h.split_cells(),
                h.route_bytes(),
            )
        };
        check!(
            configure_window_hosts,
            values(&hook),
            values(&original),
            &words
        );
        original.route_split = bit(7);
        original.route_splits = vec![(r as u32, seed as u32, 0, u32::MAX)];
        original.auth = Some(word.to_string());
        original.contact_surfaces = vec![word.to_string()];
        original.world_surface = Some(word.to_string());
        let flags = original.swift_bits();
        let (splits, routes, contacts) = (
            original.split_cells(),
            original.route_bytes(),
            original.contacts(),
        );
        for mode in 0..2 {
            rust.clear();
            if mode == 0 {
                original.emit(&mut rust);
            } else {
                original.emit_host_hooks(&mut rust);
            }
            let len = k::at_swift_job(
                &flags,
                mode,
                &splits,
                &routes,
                word.as_bytes(),
                word.as_bytes(),
                &contacts,
                &mut scratch,
                &mut dst,
            )
            .unwrap();
            assert!(len >= 0, "mode={mode} seed={seed} words={words:?} n={len}");
            let answer = &dst[..len as usize];
            if answer != rust.as_bytes() {
                let pos = answer
                    .iter()
                    .zip(rust.bytes())
                    .position(|(a, b)| *a != b)
                    .unwrap_or(rust.len().min(answer.len()));
                panic!(
                    "mode={mode} i={i} seed={seed} words={words:?} at {pos} K={:?} Rust={:?}",
                    String::from_utf8_lossy(&answer[pos..(pos + 80).min(answer.len())]),
                    String::from_utf8_lossy(&rust.as_bytes()[pos..(pos + 80).min(rust.len())])
                );
            }
            *count
                .entry(if mode == 0 { "emit" } else { "emit_host_hooks" })
                .or_default() += 1;
        }
    }
    for (name, n) in count {
        eprintln!("R11 {name} {n}");
    }
}
