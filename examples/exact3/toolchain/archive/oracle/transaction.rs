// The original install_parts is included unchanged in reference.rs. Only its
// sub-operations are scripted here. The combined gate uses the real installer.
use super::*;
use std::cell::RefCell;
type Rows = BTreeMap<String, Installed>;
#[derive(Default)]
struct Script {
    fault: u8,
    which: usize,
    index: usize,
    record: bool,
    effects: Vec<String>,
    trace: Vec<serde_json::Value>,
}
thread_local! { static FIXTURE:RefCell<Script>=RefCell::new(Script::default()); }
pub fn record(name: &str, left: &[u8], right: &[u8], reply: &[u64], job: &[u64], reason: &[u8]) {
    FIXTURE.with(|cell| {
        let mut s = cell.borrow_mut();
        if !s.record {
            return;
        }
        s.trace.push(json!([
            name,
            encoded(left),
            encoded(right),
            reply,
            job[0],
            job[4],
            job[10],
            job[2],
            encoded(&reason[..job[11] as usize])
        ]));
    });
}
fn fail() -> u8 {
    FIXTURE.with(|s| {
        let s = s.borrow();
        if s.index == s.which {
            s.fault
        } else {
            0
        }
    })
}
pub fn install_as(
    f: &Fetch,
    app: &Path,
    verify: bool,
    again: &str,
    size: Option<u64>,
    deadline: &mut Option<usize>,
    airgapped: bool,
) -> Result<Installed> {
    assert_eq!(again, OPEN);
    assert!(!verify);
    FIXTURE.with(|c| {
        let mut s = c.borrow_mut();
        let index = s.index;
        s.effects.push(format!(
            "install {} {} {size:?} {deadline:?} {airgapped}",
            f.hash,
            app.display()
        ));
        *deadline = Some(87);
        s.index = index + 1;
    });
    match fail() {
        1 => Err(refuse("toolchain.archive-size", "archive size")),
        2 => Err(refuse("toolchain.hash-mismatch", "wrong digest")),
        3 => Err(refuse("toolchain.timeout", "elapsed")),
        _ => Ok(Installed {
            directory: PathBuf::from(&f.hash),
            fetched_bytes: size.unwrap(),
        }),
    }
}
pub fn manifest_for(path: &Path, _: &str) -> Result<Manifest> {
    FIXTURE.with(|s| {
        s.borrow_mut()
            .effects
            .push(format!("manifest {}", path.display()))
    });
    if fail() == 4 {
        return Err(refuse("toolchain.manifest-mismatch", "no file"));
    }
    let id = usize::from_str_radix(path.to_str().unwrap(), 16).unwrap();
    let mut m = manifest_files(&[]);
    m.component = if fail() == 5 {
        Component::Core
    } else {
        Component::from_part_name(ALLOWED_PARTS[id - 1]).unwrap()
    };
    if fail() == 6 {
        m.commit = "b".repeat(40)
    }
    Ok(m)
}
pub mod cache {
    use super::*;
    pub fn archive_bytes(path: &Path) -> Result<u64> {
        FIXTURE.with(|s| {
            s.borrow_mut()
                .effects
                .push(format!("size {}", path.display()))
        });
        if fail() == 7 {
            return Err(refuse("toolchain.io", "marker"));
        }
        let id = u64::from_str_radix(path.to_str().unwrap(), 16).unwrap();
        Ok(100 + id + u64::from(fail() == 8))
    }
}

fn result(r: Result<Rows>) -> serde_json::Value {
    match r {
        Ok(rows) => json!(rows),
        Err(e) => json!([e.code, e.reason, e.remedy]),
    }
}
fn fetch() -> Fetch {
    Fetch {
        hash: "f".repeat(64),
        origin: "local-origin".into(),
        cache: "cache".into(),
        target: Target::WindowsX64.tag().into(),
    }
}
fn core(u: Use) -> Manifest {
    let mut m = manifest_files(&["bin/exact.exe"]);
    for name in parts_for(u) {
        let id = Component::from_part_name(name).unwrap() as u64;
        m.parts.insert(
            (*name).into(),
            Part {
                sha256: format!("{id:064x}"),
                archive_bytes: 100 + id,
            },
        );
    }
    m
}

fn compare(u: Use, m: &Manifest, requested: &[&str], fault: u8, which: usize, env: u8) {
    let f = fetch();
    let app = Path::new("beside");
    std::env::remove_var("EXACT_TOOLCHAIN_APP");
    std::env::remove_var(AIRGAPPED_ORIGIN);
    if env & 1 != 0 {
        std::env::set_var("EXACT_TOOLCHAIN_APP", "named")
    }
    if env & 2 != 0 {
        std::env::set_var(AIRGAPPED_ORIGIN, "local-origin")
    }
    if env & 4 != 0 {
        std::env::set_var(AIRGAPPED_ORIGIN, "different")
    }
    let reset = || {
        FIXTURE.with(|c| {
            *c.borrow_mut() = Script {
                fault,
                which,
                record: true,
                ..Default::default()
            }
        })
    };
    reset();
    let expected = result(install_parts(&f, m, u, requested, app));
    let effects = FIXTURE.with(|s| s.borrow().effects.clone());
    if effects.is_empty() {
        assert_eq!(
            result(exact_toolchain::install_parts(&f, m, u, requested, app)),
            expected
        );
    }
    reset();
    let actual = result(participants::run(&f, m, u, requested, app));
    assert_eq!(
        actual, expected,
        "{u:?} {requested:?} fault {fault}/{which}"
    );
    FIXTURE.with(|s| {
        let s = s.borrow();
        assert_eq!(s.effects, effects);
        println!(
            "{}",
            json!([
                "transaction",
                u as u32,
                requested.len(),
                s.trace,
                expected,
                effects
            ])
        );
    });
}
pub fn fixed() {
    for u in [
        Use::Hostless,
        Use::WebBuild,
        Use::WebMotion,
        Use::WebBake,
        Use::Browser,
        Use::IosDeviceStamp,
        Use::IosSimStamp,
    ] {
        let requested = parts_for(u);
        let m = core(u);
        for env in [0, 1, 2, 3, 4, 5] {
            compare(u, &m, requested, 0, 0, env);
        }
        for other in [
            &["javascript"][..],
            &["browser", "javascript"],
            &["browser", "browser"],
            &["", "web-bake"],
            &["managed-rust", "browser"],
            &[],
            &["a", "b", "c"],
        ] {
            compare(u, &m, other, 0, 0, 0);
        }
        for i in 0..requested.len() {
            let mut missing = m.clone();
            missing.parts.remove(requested[i]);
            compare(u, &missing, requested, 0, 0, 0);
        }
        let mut invalid = m.clone();
        invalid.version = 0;
        compare(u, &invalid, requested, 0, 0, 0);
        compare(u, &invalid, &["extra"], 0, 0, 0);
        let mut other = manifest_files(&["bin/bun.exe"]);
        other.component = Component::Javascript;
        compare(u, &other, requested, 0, 0, 0);
    }
    for which in 1..=2 {
        for fault in 1..=8 {
            compare(
                Use::Browser,
                &core(Use::Browser),
                parts_for(Use::Browser),
                fault,
                which,
                3,
            );
        }
    }
}

pub fn random(next: &mut impl FnMut() -> u64) -> bool {
    let u = [
        Use::Hostless,
        Use::WebBuild,
        Use::Browser,
        Use::WebMotion,
        Use::IosSimStamp,
        Use::WebBake,
        Use::IosDeviceStamp,
    ][next() as usize % 7];
    let mut m = manifest_files(&["bin/exact.exe"]);
    let f = fetch();
    let app = Path::new("beside");
    let requested = match next() % 7 {
        0 => &["extra"][..],
        1 => &["browser", "javascript"],
        2 => &["javascript", "browser", "browser"],
        3 => &["web-bake"],
        _ => parts_for(u),
    };
    if next() % 4 == 0 {
        m.version = next() as u32;
    }
    let view = |r: Result<Rows>| r.map(|v| v.len()).map_err(|e| (e.code, e.reason, e.remedy));
    let expected = view(exact_toolchain::install_parts(&f, &m, u, requested, app));
    assert_eq!(view(participants::run(&f, &m, u, requested, app)), expected);
    expected.is_ok()
}
