// Compile the original private modules with a controlled archive provider.
// The public record oracle separately links the shipping crate.
use exact_apple_tool::{root, Result};
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
#[path = "../src/build/auth.rs"]
mod auth;
#[path = "../src/build/delivery.rs"]
mod delivery;
mod swift_hooks {
    pub enum DeliveryHooks {
        None,
        View,
        Origin,
        Account,
    }
}
mod origin {
    pub struct Origin {
        pub account: Option<String>,
        pub envelope: Vec<u8>,
    }
}
mod origin_product {
    pub const RESOURCE: &str = "origin.plan";
    pub type Probe<'a> = &'a str;
}
fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|v| String::from(*v)).collect()
}
mod catalogue {
    use super::*;
    use std::cell::RefCell;
    thread_local! {pub static REPLY:RefCell<String>=RefCell::new(String::new());}
    pub const RELEASE_CONFIG: &str = "toolchain/device/release.toml";
    pub fn target(sim: bool) -> &'static str {
        if sim {
            "aarch64-apple-ios-sim"
        } else {
            "aarch64-apple-ios"
        }
    }
    pub fn device_cargo(_: &Path, _: &Path, _: &mut Vec<String>) -> Result<()> {
        Ok(())
    }
    pub fn run_recipe_command(_: &Path, _: (), _: &str, _: &[String]) -> Result<String> {
        Ok(REPLY.with(|s| s.borrow().clone()))
    }
}
include!("recipe.inc");
use sha2::{Sha256,Digest};
use ring::signature::{Ed25519KeyPair,KeyPair};
include!("signed.inc");
include!("extra.inc");

fn main() {
    let mut choices = vec![];
    for dir in [
        "apps/hello",
        "apps/notes",
        "apps/notebook",
        "contract/tests/fixtures/account",
    ] {
        let manifest = contract::Manifest::read(&root().join(dir)).unwrap();
        let mut header = String::new();
        let mut sources = vec![];
        let callback = auth::prepare(&manifest, &mut header, &mut sources).unwrap();
        choices.push(json!([
            dir,
            callback,
            header,
            sources
                .iter()
                .map(|p| p.strip_prefix(root()).unwrap())
                .collect::<Vec<_>>()
        ]));
    }
    let callbacks = [
        "com.exact.notebook:/oauth",
        "com.example.other:/oauth",
        "",
        "a\"b\\c\0\r\t\n\u{7f}",
        "e\u{301}💡\u{200d}",
        "'\u{8}\u{c}\u{10ffff}",
    ];
    let hooks: Vec<_> = callbacks
        .iter()
        .map(|c| json!([c, auth::hooks(c)]))
        .collect();
    let mut tags = vec![];
    for i in 0..16 {
        let cfg = (i & 1 != 0).then(Vec::new);
        let origin = (i & 2 != 0).then(|| origin::Origin {
            account: (i & 4 != 0).then(String::new),
            envelope: vec![],
        });
        tags.push(delivery::hooks(&cfg, &origin, (i & 8 != 0).then_some("probe")) as u8);
    }
    let mut links = vec![];
    let mut archives = vec![];
    for unit in ["auth", "delivery", "account-origin"] {
        let library = format!("exact_apple_{}", unit.replace('-', "_"));
        let row=json!({"reason":"compiler-artifact","target":{"name":library},"filenames":[false,".a","/x.rlib","dir/é.a","second.a"]}).to_string();
        for output in [
            String::new(),
            row.clone(),
            format!("bad\n{{}}\n{row}\n{row}"),
            row.replace("target", "wrong"),
            row.replace("compiler-artifact", "build-script"),
            row.replace("dir/é.a", "file.a/."),
            row.replace("dir/é.a", "a\\u002ea"),
            row.replace("dir/é.a", "first.a/"),
            row.replace("dir/é.a", "first.a/.."),
            row.replace("dir/é.a", "first.a/child"),
            row.replace("filenames", "filenam\\u0065s"),
            format!("{row}junk"),
        ] {
            catalogue::REPLY.with(|s| s.replace(output.clone()));
            let result = delivery::build_archive(&root(), "test", unit).map_err(|e| e.to_string());
            archives.push(json!([unit, output, result.ok()]));
        }
        catalogue::REPLY.with(|s| s.replace(row));
        if unit != "account-origin" {
            for on in [false, true] {
                let mut args = vec!["swiftc".to_owned()];
                if unit == "auth" {
                    auth::link(&mut args, on, true).unwrap()
                } else {
                    delivery::link(&mut args, on, false).unwrap()
                }
                links.push(json!([unit, on, &args[1..]]));
            }
        }
    }
    let mut recipes = vec![];
    for (unit, base, mode) in [
        ("auth", "/root", 0),
        ("delivery", "/products/row", 2),
        ("account-origin", "/cache/", 1),
        ("delivery", "", 1),
        ("auth", "products", 2),
        ("auth", "/", 2),
        ("auth", "dir/../", 2),
        ("delivery", "/work/a/.", 2),
    ] {
        let name = format!("rust-{unit}");
        let path = Path::new(base);
        let dir = match mode {
            0 => path.join("target/skelios").join(name),
            1 => path.join(name),
            _ => path.with_file_name(name),
        };
        let target = "aarch64-apple-ios-sim";
        let mut args = rust_archive_in(
            target,
            dir.to_str().unwrap(),
            &format!("exact-apple-{unit}"),
        );
        args.push("--message-format=json".into());
        recipes.push(json!([
            unit,
            target,
            base,
            mode,
            dir,
            args,
            format!("exact_apple_{}", unit.replace('-', "_"))
        ]));
    }
    println!(
        "{}",
        json!({"build":build_cases(),"recipes":recipes,"choices":choices,"hooks":hooks,"tags":tags,"links":links,"archives":archives,"header":delivery::C_HEADER})
    );
}
