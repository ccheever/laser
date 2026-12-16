#![allow(dead_code)]
mod bridge {
    pub mod library {
        include!("abi/manual.rs");
    }
}
#[path = "ad_identity.rs"]
mod adapted;
#[path = "identity.rs"]
mod original;
use serde_json::json;
use std::{env, fs, path::Path};

fn main() {
    let project = std::env::current_dir().unwrap().join("empty");
    let cfg = std::env::current_dir().unwrap().join("isolated");
    fs::create_dir_all(&project).unwrap();
    env::set_var("EXACT3_FEEDBACK_CONFIG_DIR", &cfg);
    env::set_var("GIT_CEILING_DIRECTORIES", project.parent().unwrap());
    for key in [
        "EXACT3_FEEDBACK",
        "EXACT3_AGENT_SANDBOX",
        "EXACT3_SANDBOX",
        "CI",
        "GITHUB_ACTIONS",
        "KUBERNETES_SERVICE_HOST",
        "BUILDKITE",
        "CIRCLECI",
        "GITLAB_CI",
        "EXACT3_FEEDBACK_SESSION",
    ] {
        env::remove_var(key)
    }
    if let Some(variant) = env::args().nth(1) {
        let mut checksum = 0;
        let start = std::time::Instant::now();
        for _ in 0..500 {
            macro_rules! test {
                ($provider:ident) => {{
                    let mut n = 0;
                    for i in [
                        0, 1, 15, 16, 31, 32, 55, 56, 63, 64, 65, 127, 128, 129, 1024,
                    ] {
                        let value = std::hint::black_box($provider::sha256_hex(&vec![42; i]));
                        n += value.as_bytes()[0] as usize
                    }
                    n
                }};
            }
            checksum += if variant == "k" {
                test!(adapted)
            } else {
                test!(original)
            };
        }
        println!("{} {checksum}", start.elapsed().as_nanos());
        return;
    }
    for n in [
        0, 1, 15, 16, 31, 32, 55, 56, 63, 64, 65, 127, 128, 129, 255, 256, 1024, 4096,
    ] {
        let data = (0..n).map(|i| i as u8).collect::<Vec<_>>();
        let hash = original::sha256_hex(&data);
        let hex = original::hex_encode(&data);
        assert_eq!(hash, adapted::sha256_hex(&data));
        assert_eq!(hex, adapted::hex_encode(&data));
        if n <= 129 {
            println!("{}", json!(["digest", n, hash, hex]))
        }
    }
    for _ in 0..16 {
        for uuid in [original::mint_uuid_v4(), adapted::mint_uuid_v4()] {
            assert_eq!(uuid.len(), 36);
            assert_eq!(&uuid[14..15], "4");
            assert!("89ab".contains(&uuid[19..20]));
            assert_eq!(
                uuid.split('-').map(str::len).collect::<Vec<_>>(),
                [8, 4, 4, 4, 12]
            );
        }
    }
    for v in [
        "",
        "0",
        " 0 ",
        "FALSE",
        "false",
        " off",
        "off ",
        "NeVeR",
        "off!",
        "1",
        "true",
        "yes",
        " ",
        "\u{3000}",
        " \t\n",
        "⭐",
        "fALSe\u{85}",
    ] {
        env::set_var("EXACT3_FEEDBACK", v);
        env::set_var("EXACT3_AGENT_SANDBOX", v);
        env::set_var("CI", v);
        env::set_var("EXACT3_FEEDBACK_CONFIG_DIR", v);
        env::set_var("XDG_CONFIG_HOME", "alt");
        let global = original::is_globally_disabled();
        let ephemeral = original::is_ephemeral_env();
        let agent = original::is_agent_sandbox_env();
        let path = original::config_root_dir();
        assert_eq!(global, adapted::is_globally_disabled());
        assert_eq!(ephemeral, adapted::is_ephemeral_env());
        assert_eq!(agent, adapted::is_agent_sandbox_env());
        assert_eq!(path, adapted::config_root_dir());
        assert_eq!(original::salt_file_path(), adapted::salt_file_path());
        assert_eq!(
            original::consent_config_path(),
            adapted::consent_config_path()
        );
        println!(
            "{}",
            json!(["env", v, path != Path::new("alt"), global, ephemeral, agent])
        );
    }
    env::remove_var("EXACT3_FEEDBACK_CONFIG_DIR");
    env::remove_var("XDG_CONFIG_HOME");
    for value in [" ", "here"] {
        env::set_var("HOME", value);
        assert_eq!(original::config_root_dir(), adapted::config_root_dir());
    }
    env::set_var("HOME", &cfg);
    env::set_var("EXACT3_FEEDBACK_CONFIG_DIR", &cfg);
    env::remove_var("EXACT3_FEEDBACK");
    for dir in [&project, &project.join("missing")] {
        assert_eq!(original::git_toplevel(dir), adapted::git_toplevel(dir));
        assert_eq!(original::git_common_dir(dir), adapted::git_common_dir(dir));
        assert_eq!(
            original::canonical_project_key(dir),
            adapted::canonical_project_key(dir)
        );
    }
    let key = original::canonical_project_key(&project);
    let path = adapted::consent_config_path();
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    for wild in ["ask", "local", "always", "never"] {
        for direct in [false, true] {
            let mut data = json!({"projects":{"*":{"mode":wild,"include_surface":true,"cohort_project_id":"example"}}});
            if direct {
                data["projects"][&key] =
                    json!({"mode":"always","include_surface":true,"cohort_project_id":"cohort"})
            }
            fs::write(&path, data.to_string()).unwrap();
            for disabled in [false, true] {
                env::set_var("EXACT3_FEEDBACK", if disabled { "off" } else { "on" });
                let a = serde_json::to_value(original::effective_consent(&project)).unwrap();
                let b = serde_json::to_value(adapted::effective_consent(&project)).unwrap();
                assert_eq!(a, b);
                println!("{}", json!(["policy", disabled, direct, wild, a]));
            }
        }
    }
    let salt = original::salt_file_path();
    fs::create_dir_all(salt.parent().unwrap()).unwrap();
    for n in [0, 15, 16, 17, 64] {
        let data = vec![b'x'; n];
        fs::write(&salt, &data).unwrap();
        let a = original::load_or_create_machine_salt().unwrap();
        fs::write(&salt, &data).unwrap();
        let b = adapted::load_or_create_machine_salt().unwrap();
        assert_eq!(a.len(), b.len());
        assert_eq!(b, fs::read(&salt).unwrap());
        assert_eq!(a == data, b == data);
        assert_eq!(
            original::compute_workspace_id(&project),
            adapted::compute_workspace_id(&project)
        );
        println!("{}", json!(["salt", n, a == data]));
    }
    let a = original::reset_machine_salt().unwrap();
    assert!(fs::read(&salt).unwrap().starts_with(a.as_bytes()));
    let b = adapted::reset_machine_salt().unwrap();
    assert_eq!(a.len(), b.len());
    assert!(fs::read(&salt).unwrap().starts_with(b.as_bytes()));
    // Reject writes to directories and parent creation through a regular file.
    fs::remove_file(&salt).unwrap();
    fs::create_dir(&salt).unwrap();
    assert_eq!(
        original::reset_machine_salt().unwrap_err(),
        adapted::reset_machine_salt().unwrap_err()
    );
    fs::remove_dir(&salt).unwrap();
    fs::remove_dir(salt.parent().unwrap()).unwrap();
    fs::write(salt.parent().unwrap(), b"").unwrap();
    assert_eq!(
        original::load_or_create_machine_salt().unwrap_err(),
        adapted::load_or_create_machine_salt().unwrap_err()
    );
    assert_eq!(
        original::compute_workspace_id(&project),
        adapted::compute_workspace_id(&project)
    );
}
