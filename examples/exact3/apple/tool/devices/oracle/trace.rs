fn product() -> exact_apple_tool::build::Product {
    exact_apple_tool::build::Product {
        bundle: "A.app".into(),
        executable: "A".into(),
        identifier: "org.test".into(),
        executable_bytes: 0,
        bundle_bytes: 0,
        ledger: Default::default(),
    }
}
use exact_apple_tool::{Result, interactive::*, simulator::*};
use std::{fs, time::Duration};

fn run_case(case: &str) -> Result<String> {
    let dir = std::env::temp_dir();
    if case == "pure" {
        let h = HumanSimulator {
            udid: "A".into(),
            name: "iPhone 11".into(),
            runtime: "SimRuntime.iOS-18-4".into(),
            state: "Booted".into(),
            device_type: "D".into(),
        };
        let devices = sort_candidates(std::slice::from_ref(&h), Some("A"));
        let answer = select_simulator(&devices, Some("11"), &Default::default(), None);
        write_remembered(&dir, "A")?;
        let saved = read_remembered(&dir);
        let log = log_predicate(Some(321));
        let mut child = spawn_log_stream("A", Some(321))?;
        assert!(child.wait().unwrap().success());
        return Ok(format!(
            "{saved:?} {answer:?} {log} {:?} {:?} {} {} {} {:?}",
            parse_ios_version(&h.runtime),
            parse_launch_pid("app: 321"),
            h.os_label(),
            h.is_iphone(),
            h.is_booted(),
            launch_product(&h, &product(), "exact3:///")?
        ));
    }
    if case == "cli" || case == "cli-rows" {
        leases_command();
        return Ok(String::new());
    }
    if case == "discover" {
        let sims = if cfg!(target_os = "macos") {
            list_available()?
        } else {
            let error = list_available().unwrap_err().to_string();
            assert!(error.contains("iOS Simulator launches require macOS with Xcode installed"));
            let raw = simctl(&["list", "devices", "available", "-j"])?;
            parse_available_simulators(&raw, &read_pool_udids())?
        };
        let ids = installed_on(&sims, "org.test");
        boot_and_raise(&sims[0])?;
        return Ok(format!("{sims:?} {ids:?}"));
    }
    if case == "leases" {
        let root = dir.join("leases");
        fs::create_dir_all(root.join("one")).unwrap();
        fs::create_dir_all(root.join("empty")).unwrap();
        let path = root.join("one/lease.json");
        let _owned = claim_lease(&path, "owner")?;
        // PID width can change between the baseline and a fault process.
        // Use a deterministic first read for recorded mutable buffer sizes,
        // then exercise the actual live claim and its record as before.
        let stable = dir.join("stable/one");
        fs::create_dir_all(&stable).unwrap();
        let fixture = stable.join("lease.json");
        fs::write(&fixture, r#"{"holder":"owner","device":"device"}"#).unwrap();
        assert!(claim_lease(&fixture, "other").is_err());
        let first = leases(&dir.join("stable"))?;
        assert_eq!(first[0]["holder"], "owner");
        assert_eq!(first[0]["device"], "device");
        assert!(claim_lease(&path, "other").is_err());
        record_lease(&path, "owner", Some("device"))?;
        let rows = leases(&root)?;
        assert_eq!(rows.len(), 1);
        return Ok(format!("{} {}", rows[0]["holder"], rows[0]["device"]));
    }
    if case == "dispose" || case == "shutdown" {
        return dispose("fixture").map(|_| String::new());
    }
    let mut sim = match case {
        "created" => Simulator::create()?,
        "automation" => Simulator::named_for_automation("fixture")?,
        "fresh" => Simulator::fresh_named("fixture")?,
        _ => Simulator::named("fixture")?,
    };
    match case {
        "borrowed" | "restart" | "recover" => sim.restart()?,
        "checkpoint" | "invalid" => {
            fs::write(
                dir.join("capture.json"),
                if case == "invalid" {
                    "[}"
                } else {
                    "{\"ok\":true}"
                },
            )
            .unwrap();
            return sim.tree_in(&dir, "capture.json", 9).map(|v| v.to_string());
        }
        "events" => {
            let events = sim.events()?;
            let event = events.next(
                std::time::Instant::now() + Duration::from_secs(1),
                "fixture",
            )?;
            return Ok(format!("{event:?}"));
        }
        "start" => {
            sim.adopt(-1);
            let err = sim.stop(321).unwrap_err();
            sim.free_first(&product(), "first")?;
            return Ok(format!(
                "{err} {}",
                sim.launch(&product(), "first", &["test"]).unwrap_err()
            ));
        }
        "paths" => {
            let mut item = product();
            for path in [
                "a//b/./c.app",
                "a/b/c.app",
                "./a/b/c.app",
                "a/b/c.app/",
                "/a/b/c.app",
                "/a//b/c.app/",
            ] {
                item.bundle = path.into();
                sim.install(&item)?;
            }
            sim.restart()?;
        }
        "reinstall" => {
            let mut item = product();
            sim.install(&item)?;
            sim.install(&item)?;
            item.bundle = "B.app".into();
            sim.install(&item)?;
            sim.restart()?;
        }
        "commands" => {
            sim.content_size("extra large")?;
            sim.open_url("exact3:///hello")?;
            sim.screenshot("sample image.png")?;
        }
        _ => {}
    }
    let id = sim.id.clone();
    sim.delete()?;
    Ok(id)
}

fn main() {
    if std::env::var_os("DEVICE_SKIP").is_some() {
        std::panic::set_hook(Box::new(|_| std::process::exit(78)));
    }
    let case = std::env::var("DEVICE_CASE").unwrap();
    println!("{:?}", run_case(&case).map_err(|e| e.to_string()));
}
