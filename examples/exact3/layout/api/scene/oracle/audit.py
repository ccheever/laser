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
    if std::env::var("SCENE_SKIP").ok().as_ref() == Some(&label) || crate::scene_skip_entry() {{
        eprintln!("SKIP {{}}", label);
        return Ok({fallback});
    }}
"""
        success = "LaserError::from_status(st)?;"
        assert success in code
        return code.replace("{\n", "{" + before, 1).replace(success, success + '\n    eprintln!("HIT {}",label);\n    crate::SCENE_HITS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);')

    raw = (out / "scene.rs").read_text()
    source = re.sub(r"^pub fn (la_\w+)\([^\n]*\{\n(?:    .*\n)*\}", trace, raw, flags=re.M) + GUARD
    assert entries == {label.split("/")[0] for label in labels}, entries - labels
    binding = tmp / "bindings.rs"
    binding.write_text(source)
    lib = tmp / "libscene_k.rlib"
    run("rustc", "--edition=2024", "--crate-type=rlib", "--crate-name=scene_k",
        binding, f"-Lnative={out}", "-lstatic=scene", "-o", lib)
    return lib, labels


# Every adapter entry holds a guard while it runs. A call that returns or
# unwinds without one successful K call prints MISS. SCENE_SKIP_ENTRY
# withholds every K answer while the named entry is active.
GUARD = """
pub static SCENE_HITS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
thread_local! {
    static SCENE_ACTIVE: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCENE_SEEN: std::cell::RefCell<std::collections::HashSet<&'static str>> = std::cell::RefCell::new(std::collections::HashSet::new());
}
pub struct Guard { name: &'static str, hits: u64 }
pub fn guard(name: &'static str) -> Guard {
    if SCENE_SEEN.with(|s| s.borrow_mut().insert(name)) {
        eprintln!("CALL {name}");
    }
    SCENE_ACTIVE.with(|a| a.borrow_mut().push(name));
    Guard { name, hits: SCENE_HITS.load(std::sync::atomic::Ordering::Relaxed) }
}
impl Drop for Guard {
    fn drop(&mut self) {
        SCENE_ACTIVE.with(|a| a.borrow_mut().pop());
        if SCENE_HITS.load(std::sync::atomic::Ordering::Relaxed) == self.hits {
            eprintln!("MISS {}", self.name);
        }
    }
}
fn scene_skip_entry() -> bool {
    match std::env::var("SCENE_SKIP_ENTRY") {
        Ok(e) if !e.is_empty() => SCENE_ACTIVE.with(|a| a.borrow().iter().any(|n| *n == e)),
        _ => false,
    }
}
"""


def entries(text, stem):
    """Insert a guard into every adapter function a caller can reach: a public
    function, a public method or a trait method. Private helpers get none."""
    out, names, impl, pos = [], [], None, 0
    lines = text.splitlines(keepends=True)
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("impl"):
            header = line
            j = i
            while not lines[j].rstrip().endswith("{"):
                j += 1
                header += lines[j]
            words = re.sub(r"<[^<>]*>", "", re.sub(r"<[^<>]*>", "", header)).split()
            impl = (words[1], words[3]) if "for" in words[:3] else (None, words[1])
        elif line.startswith("}"):
            impl = None
        m = re.match(r"^(\s*)(pub(?:\(crate\))? )?(?:async )?fn (\w+)", line)
        if m and (m[2] or (impl and impl[0] and m[1])) and (m[1] == "" or impl):
            name = stem + "::" + ("" if not m[1] else (f"{impl[0]} for {impl[1]}" if impl[0] else impl[1]) + "::") + m[3]
            # Find the body's brace at parenthesis depth zero.
            rest = "".join(lines[i:])
            depth = 0
            for k, c in enumerate(rest):
                depth += (c == "(") - (c == ")")
                if c == "{" and depth == 0:
                    break
            head = rest[:k + 1]
            n = head.count("\n")
            out.append(head + f'\n    let _scene_guard = scene_k::guard("{name}");')
            names.append(name)
            rest_line = rest[k + 1:].split("\n", 1)[0]
            out.append(rest_line + "\n")
            i += n + 1
            continue
        out.append(line)
        i += 1
    return "".join(out), names


def guard_adapter(src):
    """Guard the adapter text inside the adapted crate copy."""
    names = []
    for stem in ("canonical", "canonical_bytes", "interim", "receipt"):
        original = Path(f"oracle/adapter/{stem}.rs").read_text()
        guarded, found = entries(original, stem)
        p = src / f"{stem}.rs"
        text = p.read_text()
        assert text.count(original) == 1, stem
        p.write_text(text.replace(original, guarded))
        names.extend(found)
    p = src / "receipt.rs"
    text = p.read_text()
    marker = "\n        let mut words=[0;15];\n        assert!(scene_k::la_scene_geometry("
    assert text.count(marker) == 1
    p.write_text(text.replace(marker, '\n    let _scene_guard = scene_k::guard("receipt::From for Geometry::from");' + marker))
    names.append("receipt::From for Geometry::from")
    return names


# R9 controls compiled from the adapted crate. Each returns the stock answer
# on one path without calling K; the audit must refuse each.
CONTROLS = {
    # Third audit, Finding 2 (F2).
    "published_child_empty": ("receipt.rs",
        "return FragmentId(k::la_layout_job_published_child(&table, 0, 0, child.0).unwrap());",
        "return child;"),
}


def compile_callers(out, tmp, kinds=("stock", "adapted"), controls=True):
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
    labels = guarded = None
    for kind in kinds:
        src = tmp / (kind + "-src")
        if src.exists():
            shutil.rmtree(src)
        shutil.copytree(RUST / "layout/api/src", src)
        if kind == "adapted":
            library, labels = instrument(out, tmp)
            args.extend(["--cfg", "scene_audit", "--extern", f"scene_k={library}"])
            adapt(src)
            guarded = guard_adapter(src)
            p = src / "receipt.rs"
            p.write_text(p.read_text().replace("#[cfg(test)]\nimpl Workspace", "impl Workspace") +
                         "\nimpl ReceiptDiffJob { pub(crate) fn audit_blocks(&self)->usize { self.unmatched.directory_chunks() } }\n")
        shutil.copyfile("oracle/audit.rs", src / "scene_audit.rs")
        with (src / "lib.rs").open("a") as f:
            f.write("\nmod scene_audit; fn main() { scene_audit::run() }\n")
        run(*args, src / "lib.rs", "-o", tmp / kind, cwd=tmp)
    for name, (file, before, after) in (CONTROLS.items() if controls else ()):
        control = tmp / ("control-" + name)
        if control.exists():
            shutil.rmtree(control)
        shutil.copytree(tmp / "adapted-src", control)
        p = control / file
        assert p.read_text().count(before) == 1, name
        p.write_text(p.read_text().replace(before, after))
        run(*args, control / "lib.rs", "-o", tmp / ("control-" + name + ".bin"), cwd=tmp)
    return labels, guarded


def audit(out):
    tmp = out / "audit"
    tmp.mkdir(exist_ok=True)
    labels, guarded = compile_callers(out, tmp)
    return exercise(tmp, labels, guarded)


def misses(stderr):
    return sorted(set(re.findall("^MISS (.+)$", stderr, re.M)))


def calls(stderr):
    return set(re.findall("^CALL (.+)$", stderr, re.M))


def generated(tmp, seen):
    """Seeded arenas: trees, DAGs, shared chunks. Stock and K print the same lines."""
    rounds = os.environ.get("SCENE_ROUNDS", "2000")
    env = dict(os.environ, SCENE_SKIP="", SCENE_ROUNDS=rounds)
    stock, adapted = [subprocess.run([tmp / kind, "random"], cwd=tmp, capture_output=True, text=True,
                      timeout=3600, env=env) for kind in ("stock", "adapted")]
    assert stock.returncode == adapted.returncode == 0, (stock.stderr[-2000:], adapted.stderr[-2000:])
    assert not misses(adapted.stderr), misses(adapted.stderr)
    seen.update(calls(adapted.stderr))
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


def exercise(tmp, labels, guarded):
    seen = set()

    def invoke(kind, mode, skip="", entry=""):
        result = subprocess.run([tmp / kind, mode], env=dict(os.environ, SCENE_SKIP=skip, SCENE_SKIP_ENTRY=entry),
                                text=True, capture_output=True, timeout=30, cwd=tmp)
        if kind == "adapted" and not skip and not entry:
            # Every call of every adapter entry reaches K, on every path.
            assert not misses(result.stderr), (mode, misses(result.stderr))
            seen.update(calls(result.stderr))
        return result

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
        assert not misses(adapted.stderr.decode()), (mode, misses(adapted.stderr.decode()))
        seen.update(calls(adapted.stderr.decode()))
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
    # Paths that seeded K faults reached unobserved by the modes above:
    # canonical payload words, prefix-equal interned values, reuse refusal,
    # interim release, patched consumption, a step after kept, a deep drop
    # and shared chunks past the first (audit.rs payload()).
    stock, adapted = invoke("stock", "payload"), invoke("adapted", "payload")
    assert stock.returncode == adapted.returncode == 0, ("payload", stock.stderr[-2000:], adapted.stderr[-2000:])
    assert stock.stdout == adapted.stdout, "payload first difference " + next(
        f"stock {x[:300]} adapted {y[:300]}" for x, y in zip(stock.stdout.splitlines() + [""], adapted.stdout.splitlines() + [""]) if x != y)
    for entry in ("la_canonicalize_fragment_tree", "la_canonical_tree_to_bytes", "la_interim_reuse",
                  "la_interim_job_drop", "la_scene_poll", "la_scene_job/1", "la_scene_job/2",
                  "la_scene_patch_table", "la_apply_receipt"):
        assert entry in hits(adapted), ("payload", entry)
    comparisons["payload"] = dict(lines=[l.split(" ", 1)[0] for l in stock.stdout.splitlines()],
                                  sha256=hashlib.sha256(stock.stdout.encode()).hexdigest())
    # Finding 1 of the third audit: 8.4 million other live leaves of node
    # index 255 next to a two-node tree. Run the two builds one at a time.
    env = dict(os.environ, SCENE_SKIP="", SCENE_IDS_KEY="255", SCENE_IDS="8400000")
    stock, adapted = [subprocess.run([tmp / kind, "ids"], cwd=tmp, capture_output=True, text=True,
                      timeout=600, env=env) for kind in ("stock", "adapted")]
    assert stock.returncode == adapted.returncode == 0, ("ids", stock.stderr[-2000:], adapted.stderr[-2000:])
    assert stock.stdout == adapted.stdout, ("ids", stock.stdout, adapted.stdout)
    assert "HIT la_scene_poll\n" in adapted.stderr
    assert not misses(adapted.stderr), misses(adapted.stderr)
    seen.update(calls(adapted.stderr))
    comparisons["ids"] = dict(live=int(env["SCENE_IDS"]), node_index=int(env["SCENE_IDS_KEY"]),
                              result=stock.stdout.split("\n")[:-1])
    comparisons["random"] = generated(tmp, seen)
    assert seen == set(guarded), (set(guarded) - seen, seen - set(guarded))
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
    # R9 per adapter entry: withhold K's answers while one entry runs. The
    # output of some mode must change, or a caller must fail, for each.
    modes = ("ok", "unwind", "dag16", "chunked")

    def raw(kind, mode, entry=""):
        return subprocess.run([tmp / kind, mode], env=dict(os.environ, SCENE_SKIP="", SCENE_SKIP_ENTRY=entry),
                              capture_output=True, timeout=30, cwd=tmp)
    references = {mode: raw("stock", mode) for mode in modes}
    entry_trials = {}
    for name in guarded:
        outcome = None
        for mode in modes:
            trial = raw("adapted", mode, entry=name)
            if trial.returncode != references[mode].returncode:
                outcome = f"{mode}: caller failed"
                break
            if trial.stdout != references[mode].stdout:
                outcome = f"{mode}: output changed"
                break
        assert outcome, f"no mode observed K withheld from {name}"
        entry_trials[name] = outcome
    controls = {}
    for name in CONTROLS:
        trial = invoke("control-" + name + ".bin", "ok")
        missed = misses(trial.stderr)
        assert missed or trial.returncode or trial.stdout != reference.stdout, f"control {name} accepted"
        controls[name] = dict(misses=missed, returncode=trial.returncode)
    print("Runtime checks", len(panics), "panics,", len(skipped), "skips", dict(reasons),
          len(guarded), "adapter entries refused when K is withheld,", len(controls), "controls refused")
    return dict(panics=panics, skipped=skipped, comparisons=comparisons, adapter_entries=entry_trials,
                adapter_entries_refused=len(entry_trials), controls=controls)
