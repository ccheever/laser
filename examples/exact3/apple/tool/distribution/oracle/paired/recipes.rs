// Only the command runner is doubled. The stock functions construct the
// directory, recipe and link flags and parse the returned Cargo row.
use super::ffi;
use std::path::{Path, PathBuf};
type Result<T> = std::result::Result<T, String>;
fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|x| x.to_string()).collect()
}
fn root() -> PathBuf {
    "/root".into()
}
include!(concat!(env!("OUT_DIR"), "/recipe.inc"));
mod catalogue {
    use super::*;
    use std::cell::RefCell;
    include!(concat!(env!("OUT_DIR"), "/target.inc"));
    thread_local! {
        pub static COMMAND:RefCell<(PathBuf,Vec<String>,String)>=RefCell::default();
    }
    pub fn device_cargo(_: &Path, dir: &Path, args: &mut Vec<String>) -> Result<()> {
        COMMAND.with_borrow_mut(|c| {
            c.0 = dir.to_owned();
            c.1.clone_from(args)
        });
        Ok(())
    }
    pub fn run_recipe_command(_: &Path, _: (), _: &str, _: &[String]) -> Result<String> {
        Ok(COMMAND.with_borrow(|c| c.2.clone()))
    }
}
mod delivery {
    use super::*;
    include!(concat!(env!("OUT_DIR"), "/delivery.inc"));
}
pub fn hook(text: &str) -> String {
    auth::hooks(text)
}
mod auth {
    const HOOKS: &str = include_str!(concat!(env!("RUST_TREE"), "/apple/auth/swift/Hooks.swift"));
    const EXAMPLE: &str = "\"com.example.app:/oauth\"";
    use super::*;
    include!(concat!(env!("OUT_DIR"), "/auth.inc"));
}
fn pieces<'a>(cuts: &[u32], dst: &'a [u8], n: i64) -> Vec<&'a str> {
    assert_eq!(n, cuts[cuts[0] as usize] as i64);
    let mut start = 0;
    cuts[1..1 + cuts[0] as usize]
        .iter()
        .map(|&end| {
            let s = std::str::from_utf8(&dst[start..end as usize]).unwrap();
            start = end as usize;
            s
        })
        .collect()
}

pub fn compare(r: u32, text: &str, dst: &mut [u8]) {
    let mut cuts = [0; 19];
    let target = if r & 32 == 0 {
        text
    } else {
        catalogue::target(r & 16 != 0)
    };
    let unit = match r % 5 {
        0 => "auth",
        1 => "account-origin",
        2 => "delivery",
        3 => "",
        _ => text,
    };
    let library = format!("exact_apple_{}", unit.replace('-', "_"));
    let archive = format!("dir/{text}.a");
    let base = Path::new(text);
    let reply = |name: &str| {
        serde_json::json!({"reason":"compiler-artifact","target":{"name":name},"filenames":[archive]}).to_string()
    };
    catalogue::COMMAND.with_borrow_mut(|c| c.2 = reply(&library));
    assert_eq!(
        delivery::build_archive(base, target, unit).unwrap(),
        Path::new(&archive)
    );
    let n = ffi::at_distribution_recipe(
        0,
        target.as_bytes(),
        text.as_bytes(),
        unit.as_bytes(),
        &mut cuts,
        dst,
    )
    .unwrap();
    let mut args = pieces(&cuts, dst, n);
    assert_eq!(args.pop().unwrap(), library);
    catalogue::COMMAND.with_borrow(|c| {
        assert_eq!(args, c.1);
        assert_eq!(
            &dst[cuts[17] as usize..cuts[18] as usize],
            c.0.as_os_str().as_encoded_bytes()
        );
    });
    let auth = r & 1 != 0;
    let sim = r & 2 != 0;
    let enabled = r & 4 != 0;
    let mut expected = vec![];
    catalogue::COMMAND.with_borrow_mut(|c| {
        c.2 = reply(if auth {
            "exact_apple_auth"
        } else {
            "exact_apple_delivery"
        })
    });
    let link = if auth { auth::link } else { delivery::link };
    link(&mut expected, enabled, sim).unwrap();
    let op = if auth {
        ffi::at_auth_arguments
    } else {
        ffi::at_delivery_arguments
    };
    let n = op(enabled, sim, false, b"", &mut cuts, dst).unwrap();
    let request = pieces(&cuts, dst, n);
    if enabled {
        assert_eq!(
            request,
            [
                catalogue::target(sim),
                if auth { "auth" } else { "delivery" }
            ]
        );
    } else {
        assert!(request.is_empty());
    }
    let n = op(enabled, sim, true, archive.as_bytes(), &mut cuts, dst).unwrap();
    assert_eq!(pieces(&cuts, dst, n), expected);
}
