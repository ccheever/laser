// @ref LLP 0040.001.000#schema-only-revision — a single declaration for
// two real native consumers, with no additional calls on the hot path.
use super::{LASER, Trial};
use laser_ir::{k_interface, load_k_kernel_graph, load_k_program};
use std::{collections::BTreeMap, fs};

const RECORD: &str = "pub record Pair:
  left: u64
  right: u64
";
const ENTRY: &str = "from \"fields.lsrk\" import Pair
pub fn first(x: Pair) -> u64:
  facets no_gc
  certify no_alloc, no_trap
  return x.left
";

#[test]
fn only_public_copy_data_crosses_a_direct_native_edge() {
    let t = Trial::new("schema");
    let root = t.0.join("app.lsrk");
    t.write("fields.lsrk", RECORD);
    t.write("app.lsrk", ENTRY);
    let native = load_k_program(&root).unwrap();
    assert!(!native.has_errors(), "{native:?}");
    let provider = &native.modules[0];
    assert!(k_interface(provider).records.is_empty());
    let roots = BTreeMap::from([("app".to_string(), ENTRY.to_string())]);
    assert!(load_k_kernel_graph(&t.0, &roots).unwrap().has_errors());

    // An imported type can be used by its constructor alone. It cannot
    // travel implicitly through the signature of a sibling function.
    t.write("app.lsrk", "from \"fields.lsrk\" import Pair\npub fn value() -> u64:\n  let p=Pair(left: 1, right: 2)\n  return p.left\n");
    t.run(LASER, &["check", "app.lsrk"], true);
    t.write("app.lsrk", ENTRY);
    let rejected = |file, text: &str, why: &str| {
        t.write(file, text);
        let log = t.run(LASER, &["check", "app.lsrk"], false);
        assert!(log.contains(why), "{why}: {log}");
    };
    for ty in [
        "usize",
        "Slice[u8]",
        "Pool[Pair]",
    ] {
        rejected(
            "fields.lsrk",
            &RECORD.replace("u64", ty),
            "fixed-width integer",
        );
    }
    rejected("fields.lsrk", &RECORD.replace("u64", "Pair"), "finite layout");
    rejected("fields.lsrk", &RECORD.replace("left", "right"), "duplicate");
    rejected(
        "fields.lsrk",
        &RECORD.replace("record", "slab"),
        "only records",
    );
    rejected("fields.lsrk", &format!("{RECORD}{RECORD}"), "conflicts");
    let private = format!(
        "{}fn helper() -> u64:\n  return 0\n",
        RECORD.replace("pub ", "")
    );
    rejected("fields.lsrk", &private, "LSR0203");
    rejected("fields.lsrk", &format!("@export_abi\n{private}"), "LSR0203");
    t.write("fields.lsrk", RECORD);
    rejected("app.lsrk", &format!("{ENTRY}{RECORD}"), "conflicts");
    rejected(
        "app.lsrk",
        &format!("{ENTRY}fn Pair() -> u64:\n  return 1\n"),
        "conflicts",
    );
    rejected("app.lsrk", &ENTRY.replace("x.left", "x.missing"), "missing");
    rejected(
        "app.lsrk",
        &ENTRY.replace("x: Pair", "x: u64").replace("x.left", "x"),
        "LSR0202",
    );

    t.write("other.lsrk", RECORD);
    t.write("middle.lsrk", ENTRY);
    for name in ["Pair", "first"] {
        rejected(
            "app.lsrk",
            &format!("from \"middle.lsrk\" import {name}\npub fn get() -> u64:\n  return 0\n"),
            "LSR0203",
        );
    }
    rejected(
        "app.lsrk",
        &format!(
            "from \"middle.lsrk\" import first\n{}",
            ENTRY
                .replace("fields", "other")
                .replace("fn first", "fn get")
                .replace("x.left", "first(x)")
        ),
        "conflicts",
    );
}

#[test]
fn shared_layout_rebuilds_and_rechecks_private_code() {
    let t = Trial::new("schema-cache");
    let fields = format!(
        "{RECORD}fn inc(x: u64) -> u64:\n  facets no_gc\n  certify no_alloc, no_trap\n  return x+%1\n"
    );
    let reordered = fields.replace("left: u64\n  right", "right: u64\n  left");
    let hits = |provider: &str, n| {
        t.write("fields.lsrk", provider);
        let log = t.build(ENTRY, true);
        assert!(
            log.contains(&format!("\"cache_hits\":{n}")),
            "expected {n} hits for {provider} -- {log}"
        );
        t.write("check.c", "#include \"decision.h\"\nint main(void) { Pair x={.left=42,.right=7}; uint64_t y=0; return laser_first(x,&y) || y!=42; }\n");
        t.run(
            "cc",
            &["-std=c11", "check.c", "libdecision.a", "-o", "check"],
            true,
        );
        t.run("./check", &[], true);
    };
    hits(&fields, 0);
    hits(&fields, 2);
    hits(&reordered, 0);
    hits(&reordered.replace("+%1", "+%2"), 1);
    for (bad, why) in [
        (
            fields.replace("pub record", "@export_abi\nrecord"),
            "LSR0203",
        ),
        (fields.replace("+%1", "+1"), "certif"),
    ] {
        t.write("fields.lsrk", &bad);
        for clean in [false, true] {
            if clean {
                fs::remove_dir_all(t.0.join("cache")).unwrap();
            }
            if t.0.join("libdecision.a").exists() {
                fs::remove_file(t.0.join("libdecision.a")).unwrap();
            }
            let log = t.build(ENTRY, false);
            assert!(log.contains(why), "{log}");
            assert!(!t.0.join("libdecision.a").exists());
        }
        // The consumer can finish its independent compilation while the
        // provider fails verification. Only the archive requires both.
        t.write("fields.lsrk", &fields);
        t.build(ENTRY, true);
        hits(&fields, 2);
    }
}

#[test]
fn real_keys_and_local_owner_reuse_space_and_resolve_a_collision() {
    let t = Trial::new("space");
    let key = include_str!("../../../../examples/space_key.lsrk");
    let table = include_str!("../../../../examples/space_table.lsrk");
    let schema = &key[key.find("record Space:").unwrap()..key.find("record Needs:").unwrap()];
    assert!(table.contains(schema));
    let share = |source: &str| {
        format!(
            "from \"constraints.lsrk\" import Space\n{}",
            source.replace(schema, "")
        )
    };
    t.write("constraints.lsrk", &format!("pub {schema}"));
    t.write("key.lsrk", &share(key));
    t.write(
        "table.lsrk",
        &(share(table)
            + r#"
@export_abi
pub fn exercise(hash: u64, left, right: Slice[u64]) -> bool:
	facets no_gc, fuel
	var table: SpaceTable=SpaceTable()
	let first=table.intern(hash:, data: left)
	let second=table.intern(hash:, data: right)
	if first==NONE or second==NONE or first==second: return false
	let a=table.lookup(hash:, data: left)
	let b=table.lookup(hash:, data: right)
	return a==first and b==second and table.count()==2
"#),
    );
    t.write(
        "check.c",
        r#"#include "key.h"
#include "table.h"
#include <string.h>
int main(void) {
    const uint64_t hash = UINT64_C(12341709306177113913);
    Space a = {.flags_exclusion=1<<24}, b = {.flags_exclusion=1<<21};
    Needs d = {.inline_percent=1,.block_percent=1,.available_block=1};
    Key x, y;
    if (laser_space_key(&a,&d,&x) || laser_space_key(&b,&d,&y)) return 1;
    if (x.hash!=hash || y.hash!=hash) return 2;
    uint64_t l[9], r[9];
    _Static_assert(sizeof(Space)==sizeof(l), "Space must have nine words");
    memcpy(l,&x.value,sizeof l);
    memcpy(r,&y.value,sizeof r);
    if (memcmp(l,&a,sizeof l) || memcmp(r,&b,sizeof r)) return 3;
    bool ok=false;
    return laser_exercise(hash,(LaserSliceU64){l,9},(LaserSliceU64){r,9},&ok) || !ok;
}
"#,
    );
    for force in [false, true] {
        let mut args = vec![
            "build",
            ".",
            "--k-modules",
            "--release",
            "--lean",
            "--emit-abi",
            ".",
            "--static-lib",
            "./libgraph.a",
            "--json",
        ];
        if force {
            args.push("--force-all-checks");
        }
        t.run(LASER, &args, true);
        t.run(
            "cc",
            &["-std=c11", "-O3", "check.c", "libgraph.a", "-o", "check"],
            true,
        );
        t.run("./check", &[], true);
    }
}
