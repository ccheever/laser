#![allow(dead_code)]
use exact_apple_tool::{build, Result};
use std::{
    fs,
    path::{Path, PathBuf},
};
mod ledger;
use ledger as lt;
mod adapter;
mod v0;
mod k {
    include!("abi/symbols.rs");
}
include!("common.rs");

struct Seed(u64);
impl Seed {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.next() as usize % items.len()]
    }
}
#[derive(Default)]
struct Checks(std::collections::BTreeMap<&'static str, usize>);
impl Checks {
    fn hit(&mut self, op: &'static str) {
        *self.0.entry(op).or_default() += 1;
    }
    fn compare(
        &mut self,
        i: usize,
        op: &'static str,
        input: &[u8],
        expected: &[u8],
        f: impl Fn(&mut [u8]) -> std::result::Result<i64, k::LaserError>,
    ) {
        let mut data = vec![0; expected.len()];
        let n = f(&mut data);
        if n != Ok(expected.len() as i64) || expected != &data[..expected.len()] {
            panic!(
                "case {i} {op} {input:?} result {n:?}, expected {expected:?}, got {:?}",
                &data
            );
        }
        self.hit(op);
    }

    // Vary the host paths as well as the map bytes checked below. Drive the
    // real Rust and K jobs to completion in an isolated, read-only fixture.
    fn files(&mut self, i: usize, seed: u64) {
        use exact_apple_tool::ledger as reference;
        use std::os::unix::ffi::OsStringExt;
        let mut raw = b"jobs/".to_vec();
        for bit in 0..8 {
            if seed & (1 << bit) != 0 {
                raw.extend(b"./");
            }
            if seed & (256 << bit) != 0 {
                raw.push(b'/');
            }
        }
        match i % 16 {
            0 | 1 => (),
            2 => raw.extend(b"invalid/"),
            3 => raw.extend(b"bundle/../"),
            _ => {
                raw.extend(b"absent/");
                raw.extend_from_slice(&seed.to_le_bytes());
                raw.extend(b"/");
            }
        }
        let root = PathBuf::from(std::ffi::OsString::from_vec(raw));
        let map = root.join("link.map");
        let bundle = root.join(if seed & 1 == 0 { "bundle/./" } else { "bundle" });
        let exe = bundle.join(if seed & 2 == 0 { "demo" } else { "./demo" });
        let product = build::Product {
            bundle,
            executable: exe,
            identifier: String::new(),
            executable_bytes: 4,
            bundle_bytes: 5,
            ledger: Default::default(),
        };
        assert_eq!(
            reference::product_link_map(&product).map_err(|e| e.to_string()),
            adapter::product_link_map(&product).map_err(|e| e.to_string()),
            "product {i} {:?}",
            product.bundle
        );
        self.hit("product_link_map");
        assert_eq!(
            reference::of_bundle(&map, &product.bundle, &product.executable)
                .map_err(|e| e.to_string()),
            adapter::of_bundle(&map, &product.bundle, &product.executable)
                .map_err(|e| e.to_string()),
            "bundle {i} {map:?} {:?} {:?}",
            product.bundle,
            product.executable
        );
        self.hit("of_bundle");
    }
}
fn main() {
    fs::create_dir_all("jobs/bundle/nested").unwrap();
    fs::write("jobs/bundle/demo", b"demo").unwrap();
    fs::write("jobs/bundle/nested/asset", b"a").unwrap();
    fs::write(
        "jobs/link.map",
        b"# Object files:\n[1] x.o\n# Symbols:\nx\t1\t[1] \xff\n",
    )
    .unwrap();
    fs::create_dir_all("jobs/invalid/bundle").unwrap();
    fs::write("jobs/invalid/bundle/demo", b"demo").unwrap();
    fs::write("jobs/invalid/link.map", b"# Symbols:\nx\t1\t[1] n").unwrap();
    let mut g = Seed(0x1172006);
    let mut checks = Checks::default();
    let mut paths = Seed(0x1172007);
    for i in 0..1_000_000 {
        let key = g.pick(&[
            "exact_kernel",
            "std",
            "taffy",
            "url",
            "serde_json",
            "core",
            "icu_a",
            "a",
            "alloc",
            "X",
            "_",
            "9",
            "a1",
            "zZ",
            "",
        ]);
        let root = format!(
            "C{}{}{key}",
            g.pick(&["", "s_", "sZ_", "s5_", "u", "s0_", "s-", "sZZZZZZZZZZZZZ_"]),
            key.len()
        );
        let ns = g.pick(&["t", "v", "S", "C"]);
        let arg = g.pick(&[
            "m",
            "Kp",
            "Kj0_",
            "L_",
            "C3std",
            "NvC3std1a",
            "C5taffy",
            "NCNvC3std0",
            "FG_UKCEu",
            "DC1ap1xC1bEL_",
            "B0_",
            "KVC1aS1xj1_E",
            "TmmE",
            "RL_NvC5taffy0",
            "Qm",
        ]);
        let mut name = match g.next() % 9 {
            0 => format!("__ZN{}{key}17h0123456789abcdefE", key.len()),
            1 => format!("__RIN{ns}{root}1f{arg}EC1x"),
            2 => format!("__RY{arg}{root}"),
            3 => format!("__RXs_{root}mNtC3std1x"),
            4 => format!("__R{root}"),
            5 => format!("__RIC1aN{ns}{root}1fE"),
            6 => format!("__RINvC4core1f{arg}E"),
            7 => g
                .pick(&[
                    "_main",
                    "_exact_links_x",
                    "9cssparser6parser",
                    "3std9panicking12default_hook",
                    "literal string: exact3/generated/x.rs",
                    "10serde_json2de",
                    "3url6parser",
                ])
                .to_string(),
            _ => format!("__R{}{}", char::from((i % 128) as u8), root),
        };
        if g.next() % 3 == 0 {
            name.truncate(g.next() as usize % (name.len() + 1));
        }
        if g.next() % 5 == 0 {
            name.push_str(g.pick(&[".llvm.5", "$x", "\r", "_", "C3std", "B_"]));
        }
        let sym = name.as_bytes();
        let expected = lt::rust_crate(&name).map_or(0, |s| {
            ((s.as_ptr() as u64 - sym.as_ptr() as u64) << 32) | s.len() as u64
        });
        assert_eq!(k::at_ledger_rust_crate(sym), Ok(expected), "{i} {name:?}");
        checks.hit("rust_crate");
        checks.compare(i, "v0", sym, &named(&name), |dst| k::at_ledger_v0(sym, dst));
        let object = g.pick(&[
            "linker synthesized",
            "libExactTransport.a(x)",
            "libExactVectors.a(x)",
            "ExactHello.o",
            "a.a(x)",
            "compiler_builtins",
            "/tmp/foo/./",
            "lib.tbd",
            "a.dylib",
            "a.framework/x",
            "std-0123456789abcdef.o",
            "/tmp/y",
            "/",
            "..",
            "a/..",
            "",
        ]);
        // Obtain the private classification through a singleton live map.
        let label = name.trim().replace(['\r', '\n'], "");
        let label = label.trim();
        let singleton = format!("# Object files:\n[1] {object}\n# Symbols:\nx\t1\t[1] {label}");
        let reference = lt::of_link_map(singleton.as_bytes(), 1).unwrap();
        let key = reference
            .keys()
            .find(|key| key.as_str() != lt::UNOWNED)
            .unwrap();
        let mut args = vec![];
        string(&mut args, label.as_bytes());
        args.extend(object.as_bytes());
        checks.compare(i, "group", &args, key.as_bytes(), |dst| {
            k::at_ledger_group(&args, dst)
        });
        let path = format!(
            "{}{}{}",
            g.pick(&["", "/", "./", "a/", "../", "//", "/./"]),
            object,
            g.pick(&["", "/", "/./", "/app", "/.."])
        );
        let request = if let Some(parent) = Path::new(&path).parent() {
            let path = parent.join("link.map");
            let data = path.as_os_str().as_encoded_bytes();
            let mut bytes = vec![2];
            for n in [7u64, 0, 8, 0, 65, 0, data.len() as u64, 0] {
                bytes.extend(n.to_le_bytes());
            }
            bytes.extend(data);
            bytes
        } else {
            [vec![1], b"product has no build directory".to_vec()].concat()
        };
        checks.compare(i, "product_path", path.as_bytes(), &request, |dst| {
            k::at_ledger_product_link_map(path.as_bytes(), &[], 7, dst)
        });
        let end = g.pick(&["\r\n", "\n", "\n", "\n"]);
        let size = g.pick(&[
            "0",
            "0x01",
            "0x0x+f",
            "0x10000000000000000",
            " ",
            "-5",
            "0xzz",
            "a",
            "0xff",
            "FF",
            "\u{2000}+1\t",
            "\u{a0}A\u{3000}",
        ]);
        let field = g.pick(&[
            "[0] ", "[1] ", "[ 1 ] ", "[+1] ", "[abc]", "[1]", "[", "", "] ", "[01] ",
        ]);
        let mut map=format!("# Object files:{end}[1] {object}{end}# Symbols:{end}# Address{end}x\t{size}\t{field}{name}").into_bytes();
        if i % 5 == 0 {
            map.push((g.next() & 255) as u8);
        }
        // Repeated objects exercise both per-group and live-byte wrap.
        if i % 8 == 0 {
            let extra = (i / 8) % 3;
            map.extend(format!(
                "\n# Symbols:\n0\tFFFFFFFFFFFFFFFF\t[1] __RC3std\n0\t{extra}\t[1] __RC3std\n"
            ).as_bytes());
        }
        if i % 7 == 0 {
            map.extend(b"\n\n# Dead Stripped Symbols:\nx\t1\t[1] __RC3std");
        }
        if i % 11 == 0 {
            let at = g.next() as usize % map.len();
            map[at] = i as u8;
        }
        if i % 23 == 0 {
            map.extend([b'\n', i as u8, 0xff, 0xe2, 0x80]);
        }
        let total = g.next() % 256;
        let m = lt::of_link_map(&map, total);
        checks.compare(i, "of_link_map", &map, &reply(&m, ledger_bytes), |dst| {
            k::at_ledger_of_link_map(&map, total, dst)
        });
        let l = lt::live_symbols(&map);
        checks.compare(
            i,
            "live_symbols",
            &map,
            &reply(&l, |names| live_bytes(&map, names)),
            |dst| k::at_ledger_live_symbols(&map, dst),
        );
        let mut f = lt::forbidden(&map);
        let bytes = report(&f);
        checks.compare(i, "forbidden", &map, &bytes, |dst| {
            k::at_ledger_forbidden(&map, dst)
        });
        // Public reports may contain arbitrary static names. Preserve the
        // original scan comparison above before adding caller-supplied rows.
        if i % 8 == 1 {
            let names = ["ü", "αβ", "a\u{301}", "表", "🌲", "123456789012345ü"];
            for n in [u64::MAX, ((i / 8) % 3) as u64] {
                f.crates.push(lt::Held {
                    group: "caller",
                    name: names[(i / 24) % names.len()],
                    owned: n,
                    inlined: n,
                    named: n,
                });
            }
        }
        let bytes = report(&f);
        for (mode, output) in [
            strings(&f.findings()),
            strings(&f.copied_engine_findings()),
            strings(&f.named_only()),
            f.table().into_bytes(),
        ]
        .iter()
        .enumerate()
        {
            checks.compare(
                i,
                ["findings", "copied_engine_findings", "named_only", "table"][mode],
                &bytes,
                output,
                |dst| k::at_ledger_render(&bytes, mode as u32, dst),
            );
        }
        let mut measured: lt::Ledger = [
            (name.clone(), total),
            ("swift:A".to_string(), i as u64),
            ("resource:x".to_string(), g.next() & 255),
        ]
        .into();
        if i % 8 == 2 {
            measured.insert("swift:B".into(), u64::MAX);
        }
        let bytes = ledger_bytes(&measured);
        checks.compare(
            i,
            "components",
            &bytes,
            &ledger_bytes(&lt::components(&measured)),
            |dst| k::at_ledger_components(&bytes, dst),
        );
        checks.compare(
            i,
            "executable_bytes",
            &bytes,
            &lt::executable_bytes(&measured).to_le_bytes(),
            |dst| k::at_ledger_executable_bytes(&bytes, dst),
        );
        let mut data = vec![];
        string(&mut data, b"app");
        string(&mut data, &bytes);
        data.extend(&bytes);
        let v = lt::check("app", &measured, &measured, total, total);
        checks.compare(i, "check", &data, &strings(&v), |dst| {
            k::at_ledger_check(&data, total, total, dst)
        });
        checks.files(i, paths.next());
    }
    for (name, count) in checks.0 {
        println!("{name} {count}");
    }
}
