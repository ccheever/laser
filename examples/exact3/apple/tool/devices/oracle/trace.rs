use exact_apple_tool::{interactive::*, simulator::*, Result};
use std::{fs, time::Duration};

fn run_case(case: &str) -> Result<String> {
    let dir = std::env::temp_dir();
    if case == "discover" {
        let sims = list_available()?;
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
        "reinstall" => {
            let mut item = exact_apple_tool::build::Product {
                bundle: "A.app".into(),
                executable: "A".into(),
                identifier: "org.test".into(),
                executable_bytes: 0,
                bundle_bytes: 0,
                ledger: Default::default(),
            };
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
    let case = std::env::var("DEVICE_CASE").unwrap();
    println!("{:?}", run_case(&case).map_err(|e| e.to_string()));
}
