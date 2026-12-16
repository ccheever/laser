use sha2::{Digest, Sha256};
use std::path::{Component, Path, PathBuf};

fn main() {
    println!("from \"policy.lsrk\" import ts_normalize, ts_types, ts_intl, ts_digest, ts_normal, ts_package, ts_strip, ts_split, ts_column, ts_reserved, ts_binding, ts_candidate");
    candidates();
    for (i, s) in [
        "",
        "/",
        "@",
        "@a",
        "@a/",
        "@foo/pkg/file.ts",
        "@a/b?x",
        "@a/b/#v",
        "pkg/#",
        "pkg",
        "a.ts",
        "a/..",
        "..",
        "../file.ts",
        "./file.ts",
        "a/./b.ts",
        "a/../b.ts",
        "a//b.ts",
        "a/../../b.ts",
        "a.ts/",
        "a.ts/.",
        "app.contract.d.ts",
        "__exact_check.ts",
        "__exact_other",
        "app.bundle.css",
        "tsconfig.json",
        "meta.json",
        ".git/foo",
        "foo/.git",
        ".ts",
        "/abs.ts",
        "é/📘.ts",
        "node_modules/",
        "node_modules/@a",
        "node_modules/@a/b/",
        "a/node_modules/pkg/node_modules/@a/b/x",
        "xnode_modules/f",
        "node_modules/local/_bridge.ts",
        "node_modules/local/api.ts",
        "A",
        "z.test.ts",
        "a/b/c/../..",
        "a/b/../c",
        "a#b?c",
        "local/a",
    ]
    .iter()
    .enumerate()
    {
        let path = Path::new(s);
        let norm = normalize_relative(path);
        let (name, _) = split_package_specifier(s);
        let mangled = types_package_name(s);
        let pkg = node_module_pkg(s);
        let expected = if let Some(pkg) = pkg {
            let start = s.rfind("node_modules/").unwrap() + 13;
            ((start as u64) << 32) + (start + pkg.len() - 13) as u64
        } else {
            0
        };
        let collected = path.extension().is_some_and(|e| e == "ts")
            && path.components().all(|c| matches!(c, Component::Normal(_)))
            && !matches!(*s, "app.contract.d.ts" | "__exact_check.ts");
        let binding = *s != "node_modules/local/_bridge.ts" && s.starts_with("node_modules/local/");
        println!("fn test_path{i}()->bool:\n  facets no_gc, fuel\n  var dst:FixedArray[u8,128]=fixed_new()\n  let s={}",literal(s.as_bytes()));
        println!("  if ts_normal(s:,collected:true)!={collected}: return false");
        println!("  if ts_binding(s)!={binding}: return false");
        println!("  if ts_package(s)!={expected}: return false");
        println!(
            "  if ts_strip(s)!={}: return false",
            strip_query_and_fragment(s).len()
        );
        println!("  if ts_split(s)!={}: return false", name.len());
        println!(
            "  if ts_types(s:,edit dst:dst.as_mut_slice())!={}: return false",
            mangled.len()
        );
        println!(
            "  if not dst.as_slice().eq_at(0,{}): return false",
            literal(mangled.as_bytes())
        );
        if let Some(n) = norm {
            let value = n.to_str().unwrap();
            println!(
                "  if ts_normalize(s:,edit dst:dst.as_mut_slice())!={}: return false",
                value.len()
            );
            println!(
                "  if ts_reserved(dst.as_slice().take({}))!={}: return false",
                value.len(),
                is_reserved_top_level(&n)
            );
            println!(
                "  return dst.as_slice().eq_at(0,{})",
                literal(value.as_bytes())
            );
        } else {
            println!("  return ts_normalize(s:,edit dst:dst.as_mut_slice())== -1");
        }
    }
    for (i, s) in ["", "é", "é💡a", "𐐀x字\n", "plain", "abc", "𝄞𝄞"]
        .iter()
        .enumerate()
    {
        println!(
            "fn test_text{i}()->bool:\n  facets no_gc, fuel\n  let s={}",
            literal(s.as_bytes())
        );
        for col in 0..=9 {
            println!(
                "  if ts_column(s:,column:{col})!={}: return false",
                byte_column(s, col)
            );
        }
        println!("  var dst:FixedArray[u8,64]=fixed_new()\n  if ts_digest(s:,edit dst:dst.as_mut_slice())!=64: return false\n  return dst.as_slice().eq_at(0,b\"{}\")",sha256_hex(s.as_bytes()));
    }
    println!("fn test_properties()->bool:");
    for name in [
        "localeCompare",
        "toLocaleString",
        "toLocaleDateString",
        "toLocaleTimeString",
        "toLocaleLowerCase",
        "toLocaleUpperCase",
        "formatToParts",
        "formatRangeToParts",
        "Intl",
        "intl",
        "toLocale",
        "xlocaleCompare",
        "",
    ] {
        println!(
            "  if ts_intl(b\"{name}\")!={}: return false",
            is_intl_member_method(name)
        );
    }
    println!("  return true");
}
