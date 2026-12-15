"""Vectors for the demand group: public expression vectors from main.rs and
private script vectors from a probe appended to a scratch copy of the
unmodified sources. The copy's `notify` reports each mounted output to the
probe before it formats the text; nothing else in the copy changes."""
dependencies = ["geometry/dispatch"]
native_cases = ["depth"]
required = ["core_demand_pull", "core_demand_settle", "core_demand_reconcile", "core_demand_root",
            "core_demand_merge_source", "core_demand_scope", "core_demand_commit", "core_demand_define",
            "core_demand_restore", "core_demand_check_write"]
required_calls = [("exact-core-plan", "core_demand_order"), ("exact-core-plan", "core_demand_stage")]
focus_keys = {
    "graph": ["scripts", "graph_edges"],
    "evaluate": ["scripts", "values", "eval_edges"],
    "bindings": ["orders", "binding_edges"],
}


def patch(path, old, new):
    from pathlib import Path
    text = Path(path).read_text()
    assert text.count(old) == 1, old
    Path(path).write_text(text.replace(old, new))


def prepare(rust, group, generated, run):
    import shutil
    from pathlib import Path
    base = rust / "engine/core"
    shutil.copytree(base / "src", "probe")
    shutil.copyfile(group / "oracle/probe.rs", "probe/demand/k_probe.rs")
    with Path("probe/demand/edges.rs").open("a") as f:
        f.write('\n#[path = "k_probe.rs"]\npub(crate) mod k_probe;\n')
    with Path("probe/demand.rs").open("a") as f:
        f.write("\npub(crate) fn k_collect() { edges::k_probe::collect() }\n")
    with Path("probe/journal.rs").open("a") as f:
        f.write("\nimpl TouchStamp { pub(crate) fn k_words(self) -> [u64; 2] { [self.turn.0, self.watermark as u64] } }\n")
    patch("probe/demand/phases.rs", "            let mut buf = String::new();\n",
          "            super::edges::k_probe::output(id, sample.value);\n            let mut buf = String::new();\n")
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main() { demand::k_collect(); }\n")
    run("env", "OUT_DIR=" + str(generated), "rustc", "--edition", "2021", "-O", "-Cpanic=abort",
        "-Cdebug-assertions=yes", "-Awarnings", "probe/lib.rs", "-o", "probe-demand")
    run("./probe-demand")
