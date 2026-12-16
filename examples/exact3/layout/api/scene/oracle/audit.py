"""Exercise the same caller in stock Rust and through monitored K bindings."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
from integrate import adapt
from offline import checkout
from run import RUST, run


def instrument(out, tmp):
    entries = set()
    for path in Path("SOURCES").read_text().split():
        entries.update(re.findall(r"@export_abi\nfn (la_\w+)", Path(path).read_text()))
    labels = set()

    def trace(match):
        name = match[1]
        code = match[0]
        if name not in entries:
            return code
        if name == "la_scene_job":
            labels.update(f"{name}/{i}" for i in range(4))
            label = f'format!("{name}/{{}}", cmd)'
        else:
            labels.add(name)
            label = f'String::from("{name}")'
        fallback = "true" if name == "la_interim_job_job_deliver_shaping" else "Default::default()"
        before = f"""
    let label = {label};
    if std::env::var("SCENE_SKIP").ok().as_ref() == Some(&label) {{
        eprintln!("SKIP {{}}", label);
        return Ok({fallback});
    }}
"""
        success = "LaserError::from_status(st)?;"
        assert success in code
        return code.replace("{\n", "{" + before, 1).replace(success, success + '\n    eprintln!("HIT {}",label);')

    raw = (out / "scene.rs").read_text()
    source = re.sub(r"^pub fn (la_\w+)\([^\n]*\{\n(?:    .*\n)*\}", trace, raw, flags=re.M)
    assert entries == {label.split("/")[0] for label in labels}, entries - labels
    binding = tmp / "bindings.rs"
    binding.write_text(source)
    lib = tmp / "libscene_k.rlib"
    run("rustc", "--edition=2024", "--crate-type=rlib", "--crate-name=scene_k",
        binding, f"-Lnative={out}", "-lstatic=scene", "-o", lib)
    return lib, labels


def compile_callers(out, tmp):
    artifacts = run("cargo", "build", "--release", "--offline", "--locked",
                    "-p", "exact-layout", "--message-format=json", cwd=checkout(RUST,tmp/"reference"), capture=True,
                    env=dict(os.environ,CARGO_PROFILE_RELEASE_LTO="false",CARGO_PROFILE_RELEASE_PANIC="unwind"))
    libs = {a["target"]["name"]: Path(f) for a in map(json.loads, artifacts.splitlines())
            if a["reason"] == "compiler-artifact" for f in a["filenames"] if f.endswith(".rlib")}
    args = ["rustc", "--edition=2021", "-Copt-level=1", "-Cpanic=unwind", "-Cdebug-assertions=no",
            "--crate-name=exact_layout", "-Aunused",
            *sorted({f"-Ldependency={lib.parent}" for lib in libs.values()})]
    for dep in ["exact_layout_unit", "hashbrown"]:
        args.extend(["--extern", f"{dep}={libs[dep]}"])
    for kind in ("stock", "adapted"):
        src = tmp / (kind + "-src")
        if src.exists():
            shutil.rmtree(src)
        shutil.copytree(RUST / "layout/api/src", src)
        if kind == "adapted":
            library, labels = instrument(out, tmp)
            args.extend(["--cfg", "scene_audit", "--extern", f"scene_k={library}"])
            adapt(src)
            p = src / "receipt.rs"
            p.write_text(p.read_text().replace("#[cfg(test)]\nimpl Workspace", "impl Workspace") +
                         "\nimpl ReceiptDiffJob { pub(crate) fn audit_blocks(&self)->usize { self.unmatched.directory_chunks() } }\n")
        shutil.copyfile("oracle/audit.rs", src / "scene_audit.rs")
        with (src / "lib.rs").open("a") as f:
            f.write("\nmod scene_audit; fn main() { scene_audit::run() }\n")
        run(*args, src / "lib.rs", "-o", tmp / kind, cwd=tmp)
    return labels


def audit(out):
    tmp = out / "audit"
    tmp.mkdir(exist_ok=True)
    labels = compile_callers(out, tmp)
    return exercise(tmp, labels)


def generated(tmp):
    """Seeded arenas: trees, DAGs, shared chunks. Stock and K print the same lines."""
    rounds = os.environ.get("SCENE_ROUNDS", "2000")
    env = dict(os.environ, SCENE_SKIP="", SCENE_ROUNDS=rounds)
    stock, adapted = [subprocess.run([tmp / kind, "random"], cwd=tmp, capture_output=True, text=True,
                      timeout=3600, env=env) for kind in ("stock", "adapted")]
    assert stock.returncode == adapted.returncode == 0, (stock.stderr[-2000:], adapted.stderr[-2000:])
    a, b = stock.stdout.splitlines(), adapted.stdout.splitlines()
    assert len(a) == int(rounds), (len(a), rounds)
    for x, y in zip(a, b):
        assert x == y, f"first difference\nstock   {x}\nadapted {y}"
    assert len(a) == len(b)
    for entry in ("la_scene_poll", "la_canonicalize_fragment_tree", "la_absolute_boxes",
                  "la_fresh_walk", "la_apply_receipt", "la_layout_receipt_to_bytes"):
        assert f"HIT {entry}\n" in adapted.stderr, entry
    text = stock.stdout
    return dict(rounds=len(a), sha256=hashlib.sha256(text.encode()).hexdigest(),
                cold_ops=sum(int(re.search(r"cold\[ops=(\d+)", l)[1]) for l in a if "cold[ops=" in l),
                warm_receipts=text.count("warm[ops="), applied_ok=text.count("apply=Ok(Ok(()))"),
                applied_panics=text.count("apply=Err("), diff_panics=text.count("[PANIC"),
                canonical_panics=text.count("canon=PANIC"), fresh_equal=sum(
                    l.split(" scene=")[1].split()[0] == l.split(" fresh=")[1] for l in a if " fresh=" in l))


def exercise(tmp, labels):
    def invoke(kind, mode, skip=""):
        return subprocess.run([tmp / kind, mode], env=dict(os.environ, SCENE_SKIP=skip),
                              text=True, capture_output=True, timeout=30, cwd=tmp)

    def hits(result):
        return set(re.findall("^HIT (.+)$", result.stderr, re.M))

    def agrees(reference, actual):
        return actual.returncode == 0 and actual.stdout == reference.stdout and hits(actual) == labels

    reference = invoke("stock", "ok")
    actual = invoke("adapted", "ok")
    assert reference.returncode == 0, reference.stderr
    assert actual.returncode == 0, actual.stderr
    assert actual.stdout == reference.stdout, (reference.stdout, actual.stdout)
    assert agrees(reference, actual), labels - hits(actual)
    failures = {
        "la_scene_live": ["bad-diff", "bad-base", "bad-interim", "bad-child"],
        "la_canonicalize_fragment_tree": ["bad-canonical"],
        "la_absolute_boxes": ["bad-absolute"],
        "la_fresh_walk": ["bad-walk", "hole"],
        "la_apply_receipt": ["replace", "reorder", "update"],
        "la_interim_plan": ["empty", "root", "root-parent", "missing", "forward", "huge",
                            "root-first", "last-missing", "last-forward"],
    }
    panics = {}
    for entry, modes in failures.items():
        for mode in modes:
            stock = invoke("stock", mode)
            adapted = invoke("adapted", mode)
            assert stock.returncode == adapted.returncode == 101, (mode, stock.stderr, adapted.stderr)
            assert entry in hits(adapted), (mode, adapted.stderr)
            def message(result):
                return " ".join(result.stderr.split("PANIC ", 1)[1].split())
            assert message(stock) == message(adapted), (mode, stock.stderr, adapted.stderr)
            panics[mode] = message(stock)

    comparisons = {}
    for mode in ("dag4", "dag2", "dag7", "dag16", "chunked", "unwind"):
        stock, adapted = [subprocess.run([tmp / kind, mode], cwd=tmp, capture_output=True,
                          timeout=30, env=dict(os.environ, SCENE_SKIP="")) for kind in ("stock", "adapted")]
        assert stock.returncode == adapted.returncode == 0, (mode, stock.stderr, adapted.stderr)
        assert stock.stdout == adapted.stdout, mode
        data = stock.stdout
        if mode == "unwind":
            assert b"HIT la_apply_receipt\n" in adapted.stderr
            comparisons[mode] = dict(state=data.decode().strip())
        else:
            assert b"HIT la_scene_poll\n" in adapted.stderr
            assert b"HIT la_layout_receipt_to_bytes\n" in adapted.stderr
            header = re.match(rb"(?:\d+ \d+\n)+ops (\d+)\n", data)
            data = data[header.end():]
            comparisons[mode] = dict(ops=int(header[1]), bytes=len(data),
                budgets=header[0].decode().splitlines()[:-1], sha256=hashlib.sha256(data).hexdigest())
    # Finding 1 of the third audit: 8.4 million other live leaves of node
    # index 255 next to a two-node tree. Run the two builds one at a time.
    env = dict(os.environ, SCENE_SKIP="", SCENE_IDS_KEY="255", SCENE_IDS="8400000")
    stock, adapted = [subprocess.run([tmp / kind, "ids"], cwd=tmp, capture_output=True, text=True,
                      timeout=600, env=env) for kind in ("stock", "adapted")]
    assert stock.returncode == adapted.returncode == 0, ("ids", stock.stderr[-2000:], adapted.stderr[-2000:])
    assert stock.stdout == adapted.stdout, ("ids", stock.stdout, adapted.stdout)
    assert "HIT la_scene_poll\n" in adapted.stderr
    comparisons["ids"] = dict(live=int(env["SCENE_IDS"]), node_index=int(env["SCENE_IDS_KEY"]),
                              result=stock.stdout.split("\n")[:-1])
    comparisons["random"] = generated(tmp)
    reasons = Counter()
    skipped = {}
    for label in sorted(labels):
        trial = invoke("adapted", "ok", label)
        assert f"SKIP {label}\n" in trial.stderr, (label, trial.stderr)
        assert label not in hits(trial) and not agrees(reference, trial), label
        if trial.returncode:
            reason = "caller failed"
        elif trial.stdout != reference.stdout:
            reason = "output changed"
        else:
            raise AssertionError(f"caller did not observe skipped {label}")
        skipped[label] = reason
        reasons[reason] += 1
    print("Runtime checks", len(panics), "panics,", len(skipped), "skips", dict(reasons))
    return dict(panics=panics, skipped=skipped, comparisons=comparisons)
