"""Vectors for the scene group: private directory scripts from a probe
appended to a scratch copy of the unmodified sources. The copy only exposes
the pool's test hooks (a refused next page, entries allocated) outside
tests and adds two reads (live entries, entries an emptied pool keeps)."""
dependencies = []
native_cases = []
required = ["core_scene_set", "core_scene_get", "core_scene_rank", "core_scene_select", "core_scene_len",
            "core_scene_need", "core_scene_retain", "core_scene_release", "core_scene_reap",
            "core_scene_value_put", "core_scene_record_bytes", "core_scene_spare", "core_scene_page_stat",
            "core_scene_value_stat", "core_scene_compose", "core_scene_composed", "core_scene_resize",
            "core_scene_release_originals", "core_scene_take", "core_scene_ack",
            "core_scene_has_revision", "core_scene_base"]
# The engine is the product that publishes through HostPublication, freezes
# a reader and gives back what a bulk revision grew the pools to.
dependents = ["exact-core-engine"]
required_calls = [("exact-core-engine", s) for s in [
    "core_scene_give_back", "core_scene_freeze", "core_host_changed", "core_host_ready", "core_host_taken",
    "core_host_settle", "core_host_settled", "core_host_word", "core_host_recovering"]]
focus_keys = {"radix": ["trees", "trees_b", "trees_c", "trees_d", "trees_e", "radix_edges"],
              "compose": ["decisions", "compose_edges"]}


def patch(path, old, new, count=1):
    from pathlib import Path
    text = Path(path).read_text()
    assert text.count(old) == count, old
    Path(path).write_text(text.replace(old, new))


def prepare(rust, group, generated, run):
    import shutil
    from pathlib import Path
    base = rust / "engine/core"
    shutil.copytree(base / "src", "probe")
    shutil.copyfile(group / "oracle/probe.rs", "probe/k_probe.rs")
    with Path("probe/scene_delta.rs").open("a") as f:
        f.write("\n#[path = \"k_probe.rs\"]\npub(crate) mod k_probe;\n")
    # Test hooks outside tests: a pool's refused next page and its entries.
    patch("probe/slot.rs", "    #[cfg(test)]\n    pub(crate) refuse_page: bool,", "    pub(crate) refuse_page: bool,")
    patch("probe/slot.rs", "            #[cfg(test)]\n            refuse_page: false,", "            refuse_page: false,")
    patch("probe/slot.rs", "            #[cfg(test)]\n            if core::mem::take(&mut self.refuse_page) {",
          "            if core::mem::take(&mut self.refuse_page) {")
    patch("probe/shared.rs", "    #[cfg(test)]\n    pub(crate) fn allocated_slots", "    pub(crate) fn allocated_slots")
    patch("probe/shared.rs", "    #[cfg(test)]\n    pub(crate) fn refuse_page", "    pub(crate) fn refuse_page")
    # Reads only: live entries, and the entries an emptied pool keeps.
    with Path("probe/shared.rs").open("a") as f:
        f.write("\nimpl<T> Pool<T> {\n    pub(crate) fn live(&self) -> u32 {\n        self.0.borrow().live\n    }\n}\n"
                "pub(crate) fn retained_entries<T>() -> usize {\n    RETAINED / core::mem::size_of::<Entry<T>>()\n}\n")
    with Path("probe/lib.rs").open("a") as f:
        f.write("\nextern crate std; fn main() { scene_delta::k_probe::collect(); }\n")
    run("env", "OUT_DIR=" + str(generated), "rustc", "--edition", "2021", "-O", "-Cpanic=abort",
        "-Cdebug-assertions=yes", "-Awarnings", "probe/lib.rs", "-o", "probe-scene")
    run("./probe-scene")
    compose(rust, group, run)


def compose(rust, group, run):
    """Run the crate's own tests on a copy whose compose records what K's
    compose is told and what Rust decided; keep each distinct record."""
    import os, shutil, struct
    from pathlib import Path
    shutil.copytree(rust, "ws", symlinks=True, ignore=shutil.ignore_patterns("target"))
    seam = "ws/engine/core/src/scene_delta.rs"
    patch(seam, "    pub fn compose(\n        &mut self,\n        base: &ReaderProjection,",
          "    pub fn compose_original(\n        &mut self,\n        base: &ReaderProjection,")
    shutil.copyfile(group / "oracle/compose_probe.rs", "ws/engine/core/src/k_compose.rs")
    with Path(seam).open("a") as f:
        f.write("\n#[path = \"k_compose.rs\"]\nmod k_compose;\n")
    log = Path("compose.log").resolve()
    assert len(str(log)) < 300 and '"' not in str(log), log
    patch("ws/engine/core/src/k_compose.rs", "\"K_SCENE_LOG_PATH\"", "\"%s\"" % log)
    env = dict(os.environ, CARGO_TARGET_DIR=os.environ["CARGO_TARGET_DIR"] + "/scene-harvest")
    import subprocess
    print("cargo test --offline --locked -p exact-core (compose log)")
    p = subprocess.run(["cargo", "test", "--offline", "--locked", "-p", "exact-core", "--", "--skip", "core_builds_with_no_std_sysroot"], cwd="ws", env=env,
                       stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    if p.returncode:
        print(p.stdout[-4000:])
        p.check_returncode()
    data = log.read_bytes()
    words = struct.unpack("<%dQ" % (len(data) // 8), data)
    # Every distinct decision (what the slot held, the facts, the extended
    # bits, the status and the record after), with up to 24 distinct records
    # of each for the counts and the arithmetic.
    classes = {}
    distinct = dict.fromkeys(words[i:i + 24] for i in range(0, len(words), 24))
    for r in distinct:
        group = classes.setdefault((r[0], r[1], r[3], r[5], r[10]) + r[11:16], [])
        if len(group) < 24:
            group.append(r)
    seen = [r for group in classes.values() for r in group]
    out = [len(seen)] + [w for r in seen for w in r]
    print("compose records", len(words) // 24, "distinct", len(distinct), "decisions", len(classes), "kept", len(seen))
    Path("decisions.bin").write_bytes(struct.pack("<%dQ" % len(out), *out))
