"""Install the runtime adapter inside a disposable Android package."""
import re


def install(root, package):
    nav = root / "navigation"
    path = package / "src/entries_delta.rs"
    original = path.read_text()
    row = original[original.index("#[derive"):original.index("impl EntryDeltaRow")]
    magic = re.search(r"^const AH_ENTRIES_TAIL_MAGIC: u32=(\w+)", (nav / "wire.lsrk").read_text(), re.M)[1]
    src = f"pub const ENTRIES_TAIL_MAGIC: u32 = {magic};\n" + row
    src += (nav / "oracle/marshal.rs").read_text()
    src += (nav / "oracle/adapter/entries_delta.rs").read_text()
    path.write_text(src)
    return path, src


def bypasses():
    entries = {
        "is_placeholder": "false",
        "extract_entries_with": "Vec::new()",
        "mark_back_incoming": "()",
        "encode_entries_tail": "()",
        "decode_entries_tail": "None",
        "predictive_back_enabled": "false",
        "columns_disjoint_for_occlusion": "false",
    }
    return {name: (value, "mark_back_incoming_matches_scene" if name=="mark_back_incoming"
                          else "android_entries_delta_foldable_occlusion")
            for name,value in entries.items()}


def install_visits(root, package):
    # Flight replaces its entire module. Bind the shared store afterwards
    # so a stock or an adapted flight can both publish the same loan.
    src = package / "src"
    store = src / "ah_visits.rs"
    store.write_bytes((root / "navigation/oracle/adapter/visits.rs").read_bytes())
    for name, changes in {
        "lib": [
            ("snapshot_back_popped: Vec<u64>,", "snapshot_back_popped: ah_visits::PoppedVisits,"),
            ("snapshot_back_popped: Vec::new(),", "snapshot_back_popped: ah_visits::PoppedVisits::default(),"),
        ],
        "flight": [
            ("self.snapshot_back_popped = self.engine.back_popped_visits();",
             "self.snapshot_back_popped.publish(&self.engine.back_popped_visits());"),
            ("self.snapshot_back_popped.clear();", "self.snapshot_back_popped.publish(&[]);"),
        ],
        "delta": [("&self.snapshot_back_popped,", "self.snapshot_back_popped.view(),")],
    }.items():
        path = src / f"{name}.rs"
        body = path.read_text()
        for old, new in changes:
            assert body.count(old) == 1, (name, old)
            body = body.replace(old, new)
        if name == "lib":
            body += "\nmod ah_visits;\n"
        path.write_text(body)


VISIT_CALLS = ("ah_popped_publish", "ah_popped_view")


def check_visits(root, tree, work, cargo, env, record, suite, adapted):
    # Use the same boot, mirror and decoder as the pinned session tests.
    # Extend only the scratch target for this probe, then restore it
    # before the unmodified hostless suite or alternate tabs run.
    source = tree / "android/hybrid/tests/predictive_back/main.rs"
    original = source.read_bytes()
    switches = work / "abi/switch.rs"
    if adapted:
        saved = switches.read_text()
        body = saved
        for name in VISIT_CALLS:
            pos = body.index("{", body.index("pub fn " + name + "(")) + 1
            guard = 'if std::env::var("AH_SKIP").as_deref()==Ok("' + name + '"){return Ok(0);}'
            body = body[:pos] + "\n" + guard + "\n" + body[pos:]
    cmd = [*cargo, "--test", "predictive_back", "ah_back_reveals_guarded_home", "--", "--exact"]
    label = "control" if adapted else "stock"
    try:
        source.write_bytes(original + b"\n" + (root / "navigation/oracle/popped.rs").read_bytes())
        if adapted:
            switches.write_text(body)
        record.append(" ".join(cmd) + " (" + label + ")")
        result = suite(tree, cmd, env, work / f"visits_{label}.log")
        assert result["passed"] == 1
        if adapted:
            for name in VISIT_CALLS:
                record.append(" ".join(cmd) + " with AH_SKIP=" + name)
                log = work / f"bypass_{name}.log"
                failed = suite(tree, cmd, dict(env, AH_SKIP=name), log, True)
                assert failed["failed"] == 1 and "Back must reveal the retained home visit" in log.read_text()
                print("refused bypass", name, flush=True)
        return result
    finally:
        source.write_bytes(original)
        if adapted:
            switches.write_text(saved)
