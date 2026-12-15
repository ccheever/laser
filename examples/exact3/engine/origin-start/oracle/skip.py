"""Negative controls run only in a scratch build of the generated ABI."""
import json
import os
import re
import shutil
import subprocess

# Each test also runs successfully with the real bindings.
CASES = {
    **{name: ("harvest", "harvest") for name in ("path_header", "path_size", "path", "width")},
    **{name: ("reasons", "harvest_reasons") for name in ("message", "capacity", "retry")},
    **{name: ("state", "boundaries") for name in ("install", "admit", "reader", "launch", "run", "notify")},
    "hand": ("state", "harvest_state"),
    "writer": ("state", "harvest_state"),
    "deadline": ("state", "harvest_state"),
    "time": ("start", "promises::a_pump_with_nothing_queued_returns_waiting_and_changes_nothing"),
    "decode": ("flat_link", "a_flat_origin_links_only_its_envelope_reader"),
    "reason": ("start", "accounts::an_account_directory_refuses_an_installation_origin_before_any_file"),
}


def exercise(tree, scratch, run):
    bindings = (scratch/"ost.rs").read_text()
    entries = re.findall(r"^pub fn ost_(\w+)\(", bindings, re.M)
    assert sorted(entries) == sorted(CASES), entries
    directory = scratch/"skipped"
    directory.mkdir(exist_ok=True)
    shutil.copyfile(scratch/"libost.a", directory/"libost.a")

    def inject(match):
        # Return once so an unwinding Writer can still run its real destructor.
        return match[0] + '''
    static SKIPPED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if std::env::var("OST_SKIP").as_deref() == Ok("%s")
        && !SKIPPED.swap(true, std::sync::atomic::Ordering::Relaxed) {
        return Err(LaserError::Fail(987654));
    }
''' % match[1]

    (directory/"ost.rs").write_text(re.sub(r"^pub fn ost_(\w+)\(.*\{", inject, bindings, flags=re.M))
    command = ["cargo", "test", "--offline", "--locked", "-p", "exact-origin-start",
               "--no-run", "--message-format=json"]
    for target in sorted({target for target, _ in CASES.values()}):
        command.extend(["--test", target])
    os.environ["OST_LIB"] = str(directory)
    try:
        log = run(3, command, tree)
        binaries = {}
        for line in log.splitlines():
            if line.startswith("{"):
                item = json.loads(line)
                if item.get("executable"):
                    binaries[item["target"]["name"]] = item["executable"]
        rejected = {}
        for name, (target, test) in CASES.items():
            result = subprocess.run([binaries[target], "--exact", test], cwd=tree,
                                    env=dict(os.environ, OST_SKIP=name), timeout=60,
                                    text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            (directory/(name+".log")).write_text(result.stdout)
            assert (result.returncode and "Fail(987654)" in result.stdout
                    and f"test {test} ... FAILED" in result.stdout), (name, result.stdout[-800:])
            rejected["ost_"+name] = target+" --exact "+test
        print(f"{len(rejected)} skipped ABI calls rejected", flush=True)
        return rejected
    finally:
        os.environ["OST_LIB"] = str(scratch)
