use crate::{bridge::library as k, parse::Reader};

fn probe(apple: bool, mut answer: impl FnMut(u32, u32, &str) -> bool) -> [u32; 4] {
    let mut st = [0; 6];
    let mut found = false;
    let mut buf = [0; 128];
    loop {
        let n = k::xcli_setup_probe(apple, found, &mut st, &mut buf).unwrap();
        let path = std::str::from_utf8(&buf[..usize::try_from(n).unwrap()]).unwrap();
        if st[0] == 8 {
            return st[2..].try_into().unwrap();
        }
        found = answer(st[0], st[1], path);
    }
}

fn render_setup(tag: &str, check: bool, available: &[u32]) -> Outcome {
    let mut text = [0; 1024];
    let mut buf = [0; 2048];
    let n = k::xcli_setup(tag.as_bytes(), check, available, &mut text, &mut buf).unwrap();
    let mut r = Reader(&buf[..usize::try_from(n).unwrap()]);
    let len = r.num();
    Outcome::new(
        serde_json::from_slice(r.take(len)).unwrap(),
        std::str::from_utf8(r.0).unwrap(),
    )
}

pub fn setup(request: &Request) -> Outcome {
    let mut developer = PathBuf::new();
    let flags = probe(cfg!(target_os = "macos"), |op, root, key| match op {
        1 => Path::new(key).exists(),
        2 => std::env::var_os(key).is_some(),
        3 => {
            developer = PathBuf::from(std::env::var_os(key).unwrap_or_default());
            !developer.as_os_str().is_empty()
        }
        4 => Path::new(key).is_symlink(),
        5 | 6 => {
            if root == 2 {
                developer.join(key).is_dir()
            } else {
                Path::new(key).is_dir()
            }
        }
        7 => exact_toolchain_api::android_sdk::root().is_some_and(|root| {
            exact_toolchain_api::android_sdk::resolve_platform_jar(&root, true).is_ok()
        }),
        _ => unreachable!(),
    });
    render_setup(TARGET, request.flag("check"), &flags)
}

pub fn signing_unavailable(host_tag: &str) -> Diagnostic {
    let mut data = vec![0; host_tag.len() + 512];
    let n = k::xcli_signing_unavailable(host_tag.as_bytes(), &mut data).unwrap();
    let mut r = Reader(&data[..usize::try_from(n).unwrap()]);
    let diag = Diagnostic::new(ids::BUILD_SIGNING_UNAVAILABLE, r.text()).lost(r.text());
    let title = r.text();
    let command = Fix::command(
        title,
        Applicability::PossiblyWrong,
        (0..r.num()).map(|_| r.text()),
    );
    assert!(r.0.is_empty());
    diag.fix(command)
}
