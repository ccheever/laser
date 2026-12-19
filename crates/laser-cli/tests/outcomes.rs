//! @ref LLP 0034.010.000#evidence — exercise real callers, including stale objects.
use std::{fs, path::PathBuf, process::Command};

#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[path = "../../../examples/crossing/entry/tests.rs"]
mod public_entry;
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[path = "../../../examples/crossing/line/whole/tests.rs"]
mod whole_entry;
#[path = "outcomes/port_code.rs"]
mod port_code;
#[path = "outcomes/predicates.rs"]
mod predicates;
#[path = "outcomes/branch_facts.rs"]
mod branch_facts;
#[path = "outcomes/choices.rs"]
mod choices;
#[path = "outcomes/edits.rs"]
mod edits;
#[path = "outcomes/arms.rs"]
mod arms;
#[path = "outcomes/answers.rs"]
mod answers;
#[path = "outcomes/bundled.rs"]
mod bundled;
#[path = "outcomes/fields.rs"]
mod fields;
#[path = "outcomes/loans.rs"]
mod loans;
#[path = "outcomes/returned_views.rs"]
mod returned_views;
#[cfg(all(target_arch = "aarch64", target_os = "macos"))]
#[path = "../../../examples/crossing/values_proof/tests.rs"]
mod linked_values;
#[path = "outcomes/splits.rs"]
mod splits;
#[path = "../../../examples/crossing/resume/modules/tests.rs"]
mod project_clients;
#[path = "outcomes/placed.rs"]
mod placed;
#[path = "outcomes/loops.rs"]
mod loops;
#[path = "outcomes/names.rs"]
mod names;
#[path = "outcomes/native.rs"]
mod native;
#[path = "outcomes/numbers.rs"]
mod numbers;
#[path = "outcomes/operations.rs"]
mod operations;
#[path = "outcomes/places.rs"]
mod places;
#[path = "outcomes/proof_order.rs"]
mod proof_order;
#[path = "outcomes/operators.rs"]
mod operators;
#[path = "outcomes/payload.rs"]
mod payload;
#[path = "outcomes/pilot.rs"]
mod pilot;
#[path = "outcomes/reports.rs"]
mod reports;
#[path = "outcomes/resources.rs"]
mod resources;
#[path = "outcomes/direct.rs"]
mod direct;
#[path = "outcomes/record_control.rs"]
mod record_control;
#[path = "outcomes/closed_import.rs"]
mod closed_import;
#[path = "outcomes/inline_import.rs"]
mod inline_import;
#[cfg(all(target_arch="aarch64",any(target_os="macos",target_os="linux")))]
#[path = "outcomes/selected_words.rs"]
mod selected_words;
#[cfg(all(target_arch="aarch64",any(target_os="macos",target_os="linux")))]
#[path = "outcomes/only_blocks.rs"]
mod only_blocks;
#[cfg(all(target_arch="aarch64",any(target_os="macos",target_os="linux")))]
#[path = "outcomes/selected_imports.rs"]
mod selected_imports;
#[path = "outcomes/vx.rs"]
mod vx;
#[path = "outcomes/roots.rs"]
mod roots;
#[path = "outcomes/row_calls.rs"]
mod row_calls;
#[path = "outcomes/rows.rs"]
mod rows;
#[path = "outcomes/targets.rs"]
mod targets;
#[path = "outcomes/host.rs"]
mod host;
#[path = "outcomes/host_records.rs"]
mod host_records;
#[path = "outcomes/host_views.rs"]
mod host_views;
#[path = "outcomes/joins.rs"]
mod joins;
#[path = "outcomes/owner_targets.rs"]
mod owner_targets;
#[path = "outcomes/wasm_storage.rs"]
mod wasm_storage;
#[path = "outcomes/windows.rs"]
mod windows;

struct Trial(PathBuf);

impl Trial {
    fn new(label: &str) -> Self {
        use std::sync::atomic::{AtomicUsize, Ordering};
        // Parallel trials in this process can observe the same clock tick.
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let serial = NEXT.fetch_add(1, Ordering::Relaxed);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap();
        let dir = std::env::temp_dir().join(format!(
            "laser-{label}-{}-{}-{serial}",
            std::process::id(),
            nonce.as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn run(&self, tool: &str, args: &[&str], success: bool) -> String {
        let mut cmd = Command::new(tool);
        if tool == LASER {
            cmd.env("LASER_CACHE_DIR", self.0.join("cache")).env(
                "LASER_LEAN_CHECK",
                laser_verify::find_lean_check_bin()
                    .unwrap()
                    .canonicalize()
                    .unwrap(),
            );
        }
        let out = cmd.current_dir(&self.0).args(args).output().unwrap();
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(out.status.success(), success, "{tool} {args:?} {log}");
        log
    }
    fn write(&self, file: &str, text: &str) {
        fs::write(self.0.join(file), text).unwrap();
    }
    fn build(&self, src: &str, success: bool) -> String {
        self.write("decision.lsrk", src);
        self.run(
            LASER,
            &[
                "build",
                "decision.lsrk",
                "--release",
                "--lean",
                "--emit-abi",
                ".",
                "--static-lib",
                "./libdecision.a",
                "--json",
            ],
            success,
        )
    }
}
impl Drop for Trial {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
const LASER: &str = env!("CARGO_BIN_EXE_laser");
const SOURCE: &str = "pub sum Decision:
  Live
  Retired

@export_abi
pub fn classify(x: u32) -> Decision:
  facets no_gc
  certify no_alloc, no_trap
  if x==0: return Decision.Live
  return Decision.Retired

@export_abi
pub fn code(state: Decision) -> u32:
  facets no_gc
  certify no_alloc, no_trap
  match state:
    Decision.Live: return 1
    Decision.Retired:
      return 2
";

#[test]
fn check_callers_and_reject_incomplete_values() {
    let t = Trial::new("case");
    for (old, new, why) in [
        (
            "  Retired\n",
            "  Retired\n  ChildFull\n",
            "Decision.ChildFull",
        ),
        ("  Retired\n", "  Live\n  Retired\n", "duplicate"),
        ("Decision.Live: return 1", "_: return 1", "explicitly"),
        (
            "Decision.Live: return 1",
            "Decision.Retired: return 1",
            "LSR0116",
        ),
        (
            "Decision.Live: return 1",
            "Decision.Live: return as_u32(state)",
            "scalar",
        ),
        ("return 1", "return as_u32(state==Decision.Live)", "scalar"),
        ("return Decision.Retired", "return", "requires a result"),
        ("return Decision.Retired", "let y=x", "fall through"),
        ("return 2", "let y=state", "fall through"),
        ("pub sum", "sum", "public sum"),
        ("state: Decision", "edit state: Decision", "by value"),
        ("return Decision.Retired", "return 0", "type mismatch"),
    ] {
        let log = t.build(&SOURCE.replace(old, new), false);
        assert!(log.contains(why), "{new} {log}");
    }
    let nested = format!(
        "{SOURCE}\nrecord Wrapped:\n  outcome: Decision\n\npub fn pass(w: Wrapped) -> Wrapped:\n  facets no_gc\n  return w\n"
    );
    assert!(t.build(&nested, false).contains("nested outcome"));
}

#[test]
fn stale_headers_and_rust_bindings_cannot_reinterpret_a_reorder() {
    let t = Trial::new("stale");
    let swapped = SOURCE.replace("  Live\n  Retired", "  Retired\n  Live");
    let mut last = None;
    for (i, src) in [SOURCE, &swapped, SOURCE].into_iter().enumerate() {
        let log = t.build(src, true);
        let hash = log
            .split("\"lsri_hash\":\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap();
        assert_ne!(last.as_deref(), Some(hash));
        last = Some(hash.to_owned());
        if i > 0 {
            for obj in ["send.o", "receive.o"] {
                let failure = t.run("cc", &[obj, "libdecision.a", "-o", "stale"], false);
                assert!(failure.contains("laser_outcome_"), "{failure}");
            }
            for file in ["send.rs", "receive.rs"] {
                let failure = t.run(
                    "rustc",
                    &["--edition=2024", file, "-Lnative=.", "-lstatic=decision"],
                    false,
                );
                assert!(failure.contains("laser_outcome_"), "{failure}");
            }
        }
        fs::copy(t.0.join("decision.rs"), t.0.join("binding.rs")).unwrap();
        for (name, c, rust) in [
            (
                "send",
                "uint32_t n; return laser_code((Decision){LASER_Decision_Live},&n) || n!=1;",
                "assert_eq!(binding::code(binding::Decision::Live),Ok(1));",
            ),
            (
                "receive",
                "Decision d; return laser_classify(1,&d) || d.tag!=LASER_Decision_Retired;",
                "assert_eq!(binding::classify(1),Ok(binding::Decision::Retired));",
            ),
        ] {
            t.write(
                "input.c",
                &format!("#include \"decision.h\"\nint main(void){{{c}}}"),
            );
            let obj = format!("{name}.o");
            t.run("cc", &["-std=c11", "-c", "input.c", "-o", &obj], true);
            t.run("cc", &[&obj, "libdecision.a", "-o", "native"], true);
            t.run("./native", &[], true);
            let file = format!("{name}.rs");
            t.write(&file, &format!("mod binding; fn main(){{{rust}}}"));
            t.run(
                "rustc",
                &[
                    "--edition=2024",
                    &file,
                    "-Lnative=.",
                    "-lstatic=decision",
                    "-o",
                    "host",
                ],
                true,
            );
            t.run("./host", &[], true);
        }
    }
}

#[test]
fn raw_values_are_checked_in_both_directions_and_status_wins() {
    let t = Trial::new("tags");
    t.build(SOURCE, true);
    let c = fs::read_to_string(t.0.join("decision.c")).unwrap();
    let point = "Decision *out_ret) {";
    assert_eq!(c.matches(point).count(), 1);
    t.write(
        "probe.c",
        &c.replace(
            point,
            &format!(
                r#"{point}
    if (l_0==2) {{out_ret->tag=77;return LASER_OK;}}
    if (l_0==3) return LASER_OK;
    if (l_0==4) {{out_ret->tag=77;return LASER_TRAP_CONTRACT;}}"#
            ),
        ),
    );
    t.run("cc", &["-std=c11", "-O3", "-c", "probe.c"], true);
    t.write(
        "probe.rs",
        r#"
mod decision;
use decision::{Decision, LaserError::*, LaserRawTag};
fn main(){
    assert_eq!(decision::classify(0), Ok(Decision::Live));
    assert_eq!(decision::classify(2), Err(InvalidTag(77)));
    assert_eq!(decision::classify(3), Err(InvalidTag(u32::MAX)));
    assert_eq!(decision::classify(4), Err(ContractViolation));
    let mut n=99;
    let status=unsafe {decision::laser_code(LaserRawTag {tag:2}, &mut n)};
    assert_eq!(decision::LaserError::from_status(status), Err(ContractViolation));
    assert_eq!(n,99);
}"#,
    );
    t.run(
        "rustc",
        &[
            "--edition=2024",
            "probe.rs",
            "-C",
            "link-arg=probe.o",
            "-o",
            "check",
        ],
        true,
    );
    t.run("./check", &[], true);
}

#[test]
fn indexed_writes_preserve_peers_and_require_edit_authority() {
    let t = Trial::new("counters");
    let source = include_str!("../../../examples/telemetry.lsrk");
    t.write("telemetry.lsrk", source);
    t.run(LASER, &["test", "telemetry.lsrk"], true);
    for (from, to) in [
        ("edit counters: Arena", "counters: Arena"),
        ("[rx].last_rx=tick", "[rx].missing=tick"),
        ("[rx].last_rx=tick", "[rx].last_rx=true"),
        ("[rx].last_rx=tick", "[rx].last_rx=counters.pop()"),
        ("[rx].last_rx=tick", "[counters.pop()].last_rx=tick"),
        ("[rx].last_rx=tick", "[rx].last_rx+=tick"),
    ] {
        t.build(&source.replace(from, to), false);
    }
}

#[test]
fn separate_modules_use_the_same_ordered_tag_signature() {
    let t = Trial::new("import");
    t.write(
        "producer.lsr",
        r#"pub sum PrivateOrder { First
  Second }
pub sum Phase { Cold
  Hot }
pub fn flip(in x: Phase) -> Phase
  facets: no_gc
{
  match x {
    Phase.Cold => { return Phase.Hot }
    Phase.Hot => { return Phase.Cold }
  }
}
"#,
    );
    // The producer numbers Phase second. The caller imports only Phase.
    t.write(
        "caller.lsr",
        r#"use producer.{Phase, flip}
@export_abi
pub fn hot() -> bool
  facets: no_gc
{
  let result = flip(Phase.Cold)
  match result {
    Phase.Cold => { return false }
    Phase.Hot => { return true }
  }
}
"#,
    );
    let args = [
        "build",
        "caller.lsr",
        "--lean",
        "--release",
        "--emit-abi",
        ".",
        "--static-lib",
        "./libcall.a",
        "--json",
    ];
    for hits in [0, 2] {
        let log = t.run(LASER, &args, true);
        assert!(log.contains(&format!(r#""cache_hits":{hits}"#)), "{log}");
        t.write(
            "call.c",
            "#include \"caller.h\"\nint main(void) {bool b=false; return laser_hot(&b) || !b;}",
        );
        t.run(
            "cc",
            &["-std=c11", "call.c", "libcall.a", "-o", "call"],
            true,
        );
        t.run("./call", &[], true);
    }
}

#[test]
fn do_not_substitute_scalar_storage_for_a_named_element() {
    let t = Trial::new("storage");
    // A row of one scalar still needs its nominal descriptor at the ABI.
    let source = "record Row:\n  count: u32\npub fn probe(data: Slice[Row]) -> u32:\n  facets no_gc\n  return 1\n";
    t.build(source, true);
    let header = fs::read_to_string(t.0.join("decision.h")).unwrap();
    assert!(header.contains("const Row *ptr") && header.contains("laser_probe(SlabView_Row data"));
    let rust = fs::read_to_string(t.0.join("decision.rs")).unwrap();
    assert!(rust.contains("pub fn probe(data: &[Row])"));

    for ty in ["Slice[Mode]", "Arena[Mode]", "FrameBuffer[Mode]"] {
        let source = format!(
            "record Row:\n  count: u32\nsum Mode:\n  Off\n  On\npub fn probe(data: {ty}) -> u32:\n  facets no_gc\n  return 1\n"
        );
        let log = t.build(&source, false);
        assert!(log.contains("element type"), "{ty} {log}");
    }
}

#[path = "outcomes/record_calls.rs"]
mod record_calls;
#[path = "outcomes/records.rs"]
mod records;
#[path = "outcomes/shared.rs"]
mod shared;
#[path = "outcomes/signatures.rs"]
mod signatures;
#[path = "outcomes/replay.rs"]
mod replay;
#[cfg(all(target_arch="aarch64",any(target_os="macos",target_os="linux")))]
#[path = "outcomes/storage.rs"]
mod storage;
