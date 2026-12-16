"""Run each original case separately with core/saves and save-check joined.

The ordinary integration suite retains the stock game-core comparison.
This additional run distinguishes direct core calls from harness calls.
"""
from pathlib import Path
import hashlib
import json
import os
import shutil
from runtime import hits, instrument


# Require a case-specific operation even if setup reached other K code.
# The other save cases all parse the fixture or a freshly written save.
REQUIRED = {
    "argument_routes.rs": "gc_saves_direct",
    "arguments.rs": "gc_saves_plan",
    "default_codec.rs": "gd_cursor_read",
    "delivery_layouts.rs": "gc_schema_check_layouts",
    "harness.rs": "gsc_check",
    "layouts.rs": "gc_schema_check_layouts",
    "registration.rs": "gc_saves_direct",
    "report_fields.rs": "gc_saves_change",
}


def cases(here, tree, work, cfg, run):
    peer = here.parent / "core/saves"
    out = work / "peer"
    out.mkdir()
    adapter = peer / "oracle/adapter"
    os.environ["RUST_TREE"] = str(tree)
    os.environ["SAVES_CORE"] = str(peer.parent)
    run("python3", "-B", "oracle/join.py", out/"core.lsrk", cwd=peer)
    schema = peer.parent/"schema"
    data = here.parent/"data"
    # Keep GDReader and its constructor from the same data revision.
    # The slot cursor now carries a u64 absolute offset beside its window.
    reader = next(block for block in (data/"types.lsrk").read_text().split("\n\n")
                  if block.startswith("record GDReader:"))
    delivery = peer.parent/"delivery"
    joined = (out/"core.lsrk").read_text()
    for path, replacement in [(delivery/"reader.lsrk", reader),
                              (delivery/"vendor/game/data/codec.lsrk", (data/"codec.lsrk").read_text())]:
        old = path.read_text().rstrip()
        assert joined.count(old) == 1, path
        joined = joined.replace(old, replacement.rstrip())
    # Core now supplies base_find, base_scalar and base_validate. The
    # only additional text primitive used by save-check is base_compare.
    compare = (here/"vendor/base/007/text.lsrk").read_text().split("\n\n", 1)[0]
    assert compare.startswith("@export_abi\npub fn base_compare(")
    source = "\n".join([
        compare, joined,
        (schema/"registry.lsrk").read_text(), (schema/"layouts.lsrk").read_text(),
        (peer.parent/"delivery/sequence.lsrk").read_text(),
        (data/"fixed.lsrk").read_text(), (data/"slots.lsrk").read_text(),
        (here/"check.lsrk").read_text()])
    (out/"port.lsrk").write_text(source)
    run(os.environ["LASER"], "build", "port.lsrk", "--release", "--lean",
        "--emit-abi", "abi", "--static-lib", "libsaves.a", cwd=out)
    names = set((adapter/"entries").read_text().split()) | set(cfg["entries"]) | {"gc_schema_check_layouts"}
    names.update(("gd_cursor_read", "gd_slot_next", "gd_cursor_end"))
    instrument(out, sorted(names))
    os.environ["SAVES_ABI"] = os.environ["PORT_ABI"]
    os.environ["SAVES_DIR"] = str(out)
    root = out/"integrated"
    shutil.copytree(tree, root, symlinks=True, ignore=shutil.ignore_patterns(".git", "target"))
    run("python3", "-B", "oracle/adapter/overlay.py", out, cwd=peer)
    core = root/"game/core"
    # Sim::describe checks the registration layouts without loading a save.
    # The published schema transport expects the same ABI under crate::gc.
    with (core/"src/lib.rs").open("a") as f:
        f.write("\nuse self::ks as gc;\n")
    registry = core/"src/registry.rs"
    text = registry.read_text()
    start = text.index("{",text.index("pub(crate) fn check_layouts("))+1
    end = text.index("\n    }",start)
    body = (schema/"oracle/adapter/layouts.rs").read_text()
    registry.write_text(text[:start]+"\n"+body+text[end:])
    assert not (core/"build.rs").exists()
    (core/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("SAVES_DIR"));}')
    # The field-default tests call game-data directly. Use its slot
    # adapter and keep the unsafe ABI outside the safe data crate.
    src = root/"game/data/src"
    slots = src/"slots.rs"
    stock = slots.read_text().split("/// Steps over one value of")[0]
    slots.write_text(stock.replace("CodecFault, ", "")+(data/"oracle/adapter/slots.rs").read_text())
    with (src/"codec.rs").open("a") as f:
        f.write("\n"+(data/"oracle/adapter/status.rs").read_text())
    lib = out/"libgd_ffi.rlib"
    run("rustc", "--crate-type=rlib", "--edition=2021", "--crate-name", "gd_ffi",
        out/"trace.rs", "-o", lib, cwd=root/"game")
    # Let Cargo propagate the library search path to dependents. Global
    # flags naming this scratch run would invalidate the entire GPU build.
    assert not (src.parent/"build.rs").exists()
    (src.parent/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search={}",env!("SAVES_DIR"));}')
    with (src/"lib.rs").open("a") as f:
        f.write("\nextern crate gd_ffi;\n")
    crate = root/"game"/cfg["dir"]
    shutil.copytree(here/"oracle/adapter", crate/"src", dirs_exist_ok=True)
    package = "exact-game-"+cfg["name"]
    # Preserve the tests and select the binaries Cargo actually produced.
    result = run("cargo", "test", "--offline", "--locked", "--no-run",
                 "--message-format=json", "-p", package, cwd=root/"game")
    files = {}
    negative = {}
    for line in result.stdout.splitlines():
        if not line.startswith("{"):
            continue
        row = json.loads(line)
        if row.get("reason")!="compiler-artifact" or not row.get("executable"):
            continue
        path = Path(row["target"]["src_path"])
        if path.parent != crate/"tests":
            continue
        assert path.read_bytes()==(tree/"game"/cfg["dir"]/"tests"/path.name).read_bytes()
        exe = Path(row["executable"])
        listing = run(exe, "--list", "--format", "terse", cwd=crate).stdout
        selected = [s[:-6] for s in listing.splitlines() if s.endswith(": test")]
        assert selected, path.name
        files[path.name] = {}
        for case in selected:
            command = [exe, "--include-ignored", "--exact", case, "--test-threads=1"]
            test = run(*command, cwd=crate)
            assert "1 passed; 0 failed" in test.stdout, test.stdout[-450:]
            calls = sorted(hits(test.stdout))
            files[path.name][case] = calls
            key = path.name+"/"+case
            if key == "registration.rs/seeded_registration_panic_is_refused":
                # This unit test passes a panic closure to a Rust helper.
                assert not calls
                continue
            required = REQUIRED.get(path.name, "gc_saves_parse")
            assert required in calls, (key, required, calls)
            # A should_panic case may catch a particular injected failure.
            # Require a nonzero test exit for at least one skipped entry.
            for name in [required]+[other for other in calls if other != required]:
                os.environ["PORT_SKIP_ENTRY"] = name
                try:
                    r = run(*command, cwd=crate, allow=True)
                finally:
                    os.environ.pop("PORT_SKIP_ENTRY")
                assert "@skip="+name+"\n" in r.stdout and name not in hits(r.stdout)
                if r.returncode:
                    negative[key] = dict(entry=name, exit=r.returncode)
                    break
            assert key in negative, (key, calls)
        print("Core cases", path.name, len(selected),
              "with K", sum(bool(v) for v in files[path.name].values()), flush=True)
    assert set(files)=={p.name for p in (crate/"tests").glob("*.rs")}
    return dict(join_sha256=hashlib.sha256(source.encode()).hexdigest(),
                calls=files, refused=negative)
