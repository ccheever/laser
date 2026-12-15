use super::*;

pub fn emit() {
    println!(
        "pub fn test_sec_memory() -> bool:\n\tfacets no_gc, fuel
	var rows: Arena[SecRow]=arena_new(0)
	var data: Arena[u8]=arena_new(0)
	var trace: FixedArray[u32,32]=fixed_new()
	var dst: FixedArray[u8,64]=fixed_new()"
    );
    let store = OAuthMemoryStore::new();
    let lease = store.lease().unwrap();
    let mut held = None;
    for (k, v) in [
        ("auth.session", Some("previous")),
        ("asset.001", Some("")),
        ("token", Some("abc")),
        ("asset.000", Some("zero")),
        ("asset.002", Some("😀")),
        ("auth.session", Some("next")),
        ("asset.001", Some("one")),
        ("asset.002", None),
        ("asset.000", None),
        ("asset.000", None),
        ("auth.session", None),
        ("token", None),
    ] {
        lease.write_credential(k, v).unwrap();
        println!("\tif sec_write(edit rows:,edit data:,name: {},value: {},present: {},exclusive: false)!=0: return false",bytes(k),bytes(v.unwrap_or("")),v.is_some());
        for key in [k, "auth.session", "asset.001", "token"] {
            let value = lease.read_credential(key).unwrap();
            let width = value.as_ref().map_or(u32::MAX, |s| s.len() as u32);
            println!("\tif sec_read(rows:,data:,name: {},edit dst: dst.as_mut_slice(),edit trace: trace.as_mut_slice())!={width}: return false",bytes(key));
            if let Some(value) = value {
                println!(
                    "\tif not gr_eq(a: dst.as_slice().take({width}),b: {}): return false",
                    bytes(value)
                );
            }
        }
    }
    for name in [
        "auth.flight.a",
        "auth.flight.a",
        "auth.flight.b",
        "",
        "auth.flight.a",
    ] {
        if name.is_empty() {
            drop(held.take());
            println!("\tif sec_write(edit rows:,edit data:,name: b\"auth.flight.a\",value: b\"\",present: false,exclusive: false)!=0: return false");
            continue;
        }
        let status = match store.try_flight(name) {
            Ok(f) => {
                if held.is_none() {
                    held = Some(f);
                }
                0
            }
            Err(SecretError::Busy) => 2,
            _ => panic!(),
        };
        println!("\tif sec_write(edit rows:,edit data:,name: {},value: b\"\",present: true,exclusive: true)!={status}: return false",bytes(name));
    }
    println!("\treturn true");
    println!("pub fn test_sec_lock() -> bool:\n\tfacets no_gc, fuel");
    for (lock, permit) in [(true, true), (false, false), (true, false), (false, true)] {
        store.set_locked(false);
        let outcome = lease.write_credential_if("session", Some("login"), &mut || {
            store.set_locked(lock);
            permit
        });
        let status = match outcome {
            Ok(true) => 0,
            Ok(false) => 2,
            Err(SecretError::UnavailableBeforeFirstUnlock(_)) => 1,
            _ => panic!(),
        };
        println!("\tif sec_access(locked: {lock},permitted: {permit})!={status}: return false");
    }
    let deadline = std::time::Instant::now();
    assert_eq!(
        wait_for_lease::<()>(deadline, || Ok(None)),
        Err(SecretError::Busy)
    );
    println!("\treturn sec_wait(expired: true,remaining_ns: 0)==18446744073709551615");
}
