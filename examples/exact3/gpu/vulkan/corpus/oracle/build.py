"""Link the published Vulkan owners and the device validation provider in scratch."""
import hashlib
import os
from pathlib import Path
import re


def build(g, here, bench, replay_only=False):
    root = here.parent
    files = []
    for owner in (["commands"] if bench else ["commands", "queue"]):
        folder = root/owner
        files.extend(folder/name for name in (folder/"join.txt").read_text().split())
    owner_source = "\n".join(path.read_text() for path in files)
    if not bench:
        # Hash continuation needs the status constants and gm_put.
        # Leave the unused text operations with their separate provider graph.
        manifest = root/"vendor/manifest"
        owner_source += "\n"+(manifest/"bytes.lsrk").read_text().split("fn gm_number(")[0]
        owner_source += "\n"+(manifest/"hash.lsrk").read_text()
    (g.S/"owners.lsrk").write_text(owner_source)
    entries = ["gv_commands_classify"]
    source = owner_source
    if not bench:
        device = root/"vendor/device"
        order = (device/"sources.order").read_text().split()
        providers = [device/name for name in order[:order.index("validate.lsrk")+1]]
        for path in providers:
            if "base" not in path.parts:
                continue
            snapshots = sorted((root.parent.parent/"base/snapshot").glob("[0-9][0-9][0-9]"))
            if snapshots:
                assert path.read_bytes() == (snapshots[-1]/path.name).read_bytes()
                print(path.name, "matches", snapshots[-1].name)
            else:
                # The lead checks base before staging just the Vulkan tree.
                assert (root/"GROUPS.tsv").exists() and str(root).startswith(os.environ["CARGO_TARGET_DIR"])
        source += "\n" + "\n".join(path.read_text() for path in providers)
        entries.extend(["gv_queue_reap", "gv_queue_faults", "gd_init", "gd_validate", "gd_reason", "gd_commit", "gm_sha_chunk"])
        for name in entries:
            if name.startswith("gd_"):
                source = source.replace("pub fn "+name+"(", "@export_abi\npub fn "+name+"(")
    unit = g.S/"unit.lsrk"
    unit.write_text(source)
    output = g.run([g.laser, "build", unit, "--release", "--lean", "--emit-abi",
                    g.S/"abi", "--static-lib", g.S/"libunit.a"], "lean")
    yes, total = map(int, re.search(r"(\d+)/(\d+) CheckIr sites approved by Lean", output).groups())
    if replay_only:
        return
    binding = (g.S/"abi/unit.rs").read_text()
    if not bench:
        for name in entries:
            skip = '\n    if std::env::var("GV_BYPASS").as_deref()==Ok("'+name+'"){return Ok(Default::default())}\n'
            binding, n = re.subn(r"(?m)^pub fn "+name+r"\([^\n]+\{", lambda m: m[0]+skip, binding)
            assert n == 1, name
    (g.S/"bridge.rs").write_text(binding)
    g.run(["rustc", "--edition=2024", "-O", "--crate-type=rlib", "--crate-name", "bridge",
           g.S/"bridge.rs", "-L", f"native={g.S}", "-lstatic=unit", "-o", g.S/"libbridge.rlib"], "bridge")
    return dict(approved=yes, total=total, residual=total-yes,
                sha256=hashlib.sha256(source.encode()).hexdigest()), entries
