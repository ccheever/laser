// Separate probes exercise the actual fixture builders and verifier. No device is booted.
use exact_module_schema::{local, Target};
use std::{fs, path::Path, process::Command};

mod fixture {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/native_views/fixture.rs"));
}

fn surface(root: &Path, target: Target, id: &str, stem: &str) -> Vec<u8> {
    let schema = local::load(root, id, target).unwrap();
    let input = super::schema::surface(&schema,id,&format!("Local{stem}"),stem,&[]);
    super::bridge::validated(|dst| super::bridge::ffi::at_packages_resolve(target as u8,&input,dst))
}

fn command(cmd: &mut Command) {
    let output = cmd.output().unwrap();
    assert!(output.status.success(), "{cmd:?}: {}", String::from_utf8_lossy(&output.stderr));
}

fn run(mac: bool) {
    let (platform,target,sdk,triple) = if mac {
        ("macos",Target::Macos,"macosx","arm64-apple-macos14.0")
    } else {
        ("ios",Target::Ios,"iphonesimulator","arm64-apple-ios17.0-simulator")
    };
    let panels = tempfile::tempdir().unwrap();
    fixture::create(panels.path(), platform);
    for (id,stem) in [("local/first","First"),("local/other","Other")] {
        let data = surface(panels.path(),target,id,stem);
        assert!(data[0] != 0 || data[1] != 0);
    }

    let route = tempfile::tempdir().unwrap();
    fixture::cold_route(route.path(), platform);
    assert_eq!(&surface(route.path(),target,"local/entry","Entry")[..2], &[1,1]);
    let mut packages = super::local::Packages::default();
    packages.routes = local::protocol_routes(route.path()).unwrap();
    assert!(packages.url_schemes().iter().any(|s| s=="sample"));
    assert!(packages.route_source(mac,None).unwrap().contains("/p?url="));

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture::document(root, platform);
    assert_eq!(&surface(root,target,"local/document","Document")[..2], &[1,0]);
    let app = root.join("Probe.app");
    let base = if mac { app.join("Contents") } else { app.clone() };
    let resources = if mac { base.join("Resources") } else { base.clone() };
    let executables = if mac { base.join("MacOS") } else { base.clone() };
    fs::create_dir_all(&resources).unwrap();
    fs::create_dir_all(&executables).unwrap();
    fs::write(base.join("Info.plist"),r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Probe</string>
<key>CFBundleIdentifier</key><string>dev.exact.PackageProbe</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleVersion</key><string>1</string>
</dict></plist>"#).unwrap();
    let mut graph = super::sdk::Graph::default();
    graph.frameworks(&root.join("modules/document").join(platform),sdk).unwrap();
    let mut args = vec![];
    graph.link(&resources,triple,&mut args).unwrap();
    assert!(args.ends_with(&["-framework".into(),"FolioKit".into()]));
    let main = root.join("probe.c");
    fs::write(&main, "int main(void) { return 0; }").unwrap();
    command(Command::new("xcrun").args(["--sdk",sdk,"clang","-target",triple])
        .arg(main).args(&args).arg("-o").arg(executables.join("Probe")));
    super::sign_frameworks(&base,"-",false).unwrap();
    command(Command::new("/usr/bin/codesign").args(["--force","--sign","-"]).arg(&app));
    fixture::verify_document(&base);
}

#[test]
fn ios_package_inputs() { run(false); }

#[test]
fn mac_package_inputs() { run(true); }

include!(concat!(env!("AT_WORK"),"/challenge.rs"));
