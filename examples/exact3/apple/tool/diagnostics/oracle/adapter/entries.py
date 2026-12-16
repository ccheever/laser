"""R9 per adapter entry (WORKAROUNDS, "What 31 reviews found most often", 1).
The entry list is generated from the unmodified Rust: every function of
lib.rs and failure.rs that the overlay replaces. One build carries, at the
top of each adapter entry, that entry's unmodified Rust body behind a
switch (DIAG_RUST_SEED). The driver (entries.rs) runs every entry in its
own thread under traced bindings. A seeded entry must reach K differently
from the unseeded run; an entry whose adapter body is the Rust body itself
(it only delegates to other entries) is listed as identical instead."""
import json, os, re, subprocess, sys
from collections import Counter
from .overlay import work, tree, tool, reference, traced, base, install, test

def skip(s, i):
    """Index after a string, char literal or comment starting at i, else i."""
    if s.startswith("//", i):
        return s.index("\n", i)
    m = re.match(r'r(#*)"', s[i:])
    if m and (i == 0 or not (s[i-1].isalnum() or s[i-1] == "_")):
        return s.index('"' + m[1], i + len(m[0])) + 1 + len(m[1])
    if s[i] == '"':
        j = i + 1
        while s[j] != '"':
            j += 2 if s[j] == "\\" else 1
        return j + 1
    if s[i] == "'":
        if s[i+1] == "\\":
            return s.index("'", i + 3) + 1
        if s[i+2] == "'":
            return i + 3
    return i

def close(s, i, open_, shut):
    """Index of the bracket closing the one at i."""
    depth = 0
    while True:
        j = skip(s, i)
        if j != i:
            i = j
            continue
        if s[i] == open_:
            depth += 1
        elif s[i] == shut:
            depth -= 1
            if depth == 0:
                return i
        i += 1

def functions(s):
    """(key, params, body start, body end) for every top-level fn and every
    fn of a top-level impl, in order. The key names the impl and the fn,
    with its ordinal among equal keys; a fn under the other target's cfg
    is left out."""
    blocks = []
    for m in re.finditer(r"(?m)^(impl[^{]*|(?:pub )?mod \w+ )\{", s):
        blocks.append((m.start(), close(s, m.end() - 1, "{", "}"), re.sub(r"\s+", "", m[1])))
    other = 'cfg(target_os = "macos")' if sys.platform != "darwin" else 'cfg(not(target_os = "macos"))'
    out, count = [], Counter()
    for m in re.finditer(r"\bfn (\w+)\s*(<[^>]*>)?\(", s):
        inside = [h for a, b, h in blocks if a < m.start() < b]
        line = s.rfind("\n", 0, m.start()) + 1
        previous = s[s.rfind("\n", 0, line - 1) + 1:line]
        if inside and inside[0].startswith("mod") or other in previous:
            continue
        if not inside and s[line:m.start()].strip() not in ("", "pub", "pub(crate)"):
            continue
        p0 = m.end() - 1
        p1 = close(s, p0, "(", ")")
        b0 = s.index("{", p1)
        b1 = close(s, b0, "{", "}")
        key = (inside[0] if inside else "") + "::" + m[1]
        out.append((f"{key}#{count[key]}", m[1], s[p0+1:p1], b0, b1))
        count[key] += 1
    return out

def names(params):
    out, depth, cur = [], 0, ""
    for c in params + ",":
        if c in "<([": depth += 1
        if c in ">)]": depth -= 1
        if c == "," and depth == 0:
            cur = cur.strip()
            if cur and "self" not in cur.split(":")[0]:
                out.append(cur.split(":")[0].strip())
            cur = ""
        else:
            cur += c
    return out

def uses(s):
    return "".join("#[allow(unused_imports)] " + m[0] + "\n" for m in re.finditer(r"(?m)^use [^;]+;", s))

def norm(body):
    # Inside `impl Failure`, Self and Failure name the same type.
    return re.sub(r"\s+", "", body).replace("Self::", "Failure::")

def seeded(adapter, original, switch):
    """The adapter text with each original body behind the switch."""
    prelude = uses(original)
    rust, labels, named = {}, {}, Counter()
    found = functions(original)
    total = Counter(f[1] for f in found)
    for key, name, params, b0, b1 in found:
        rust[key] = (name, params, original[b0+1:b1])
        labels[key] = name if total[name] == 1 else f"{name}#{named[name]}"
        named[name] += 1
    edits, identical, seeds = [], [], []
    for key, name, params, b0, b1 in functions(adapter):
        if key not in rust:
            continue
        _, oparams, body = rust[key]
        rename = "".join(f"let {o} = {a.removeprefix('mut ')};\n" for a, o in zip(names(params), names(oparams))
                         if o.removeprefix("mut ") != a.removeprefix("mut "))
        label = labels[key]
        same = body
        for a, o in zip(names(params), names(oparams)):
            same = re.sub(rf"\b{re.escape(o.removeprefix('mut '))}\b", a.removeprefix("mut "), same)
        if norm(same) == norm(adapter[b0+1:b1]):
            identical.append(label)
            continue
        seeds.append(label)
        edits.append((b0 + 1, f'\n    if {switch}("{label}") {{ return {{ {prelude.rstrip()}\n{rename}{body} }}; }}\n'))
    for at, text in sorted(edits, reverse=True):
        adapter = adapter[:at] + text + adapter[at:]
    # Original private helpers the adapter no longer has (lib.rs target)
    # serve only the seeded bodies.
    have = {key for key, *_ in functions(adapter)}
    helpers = []
    for key, name, params, b0, b1 in found:
        if key.startswith("::") and key not in have:
            m = list(re.finditer(rf"(?m)^(pub(\([a-z]+\))? )?fn {name}\b", original[:b0]))[-1]
            helpers.append((name, "pub(super) " + original[m.end() - len(f"fn {name}"):b1 + 1]))
    for m in re.finditer(r"(?m)^(?:pub )?const (\w+):[^;]*;", original):
        if not re.search(rf"\bconst {m[1]}\b", adapter):
            helpers.append((m[1], "pub(super) " + m[0].removeprefix("pub ")))
    if helpers:
        adapter += ("\n#[allow(dead_code, unused_imports)]\nmod diag_rust_helpers {\nuse super::*;\n" + prelude
                    + "\n".join(t for _, t in helpers) + "\n}\n#[allow(unused_imports)]\nuse diag_rust_helpers::{"
                    + ", ".join(n for n, _ in helpers) + "};\n")
    return adapter, seeds, identical

def errors(stdout):
    return [v["message"]["rendered"] for v in map(json.loads, stdout.splitlines())
            if v.get("reason") == "compiler-message" and v["message"]["level"] == "error"]

def counts(path):
    threads = {}
    for line in path.read_text().splitlines() if path.exists() else []:
        name, entry = line.split("\t")
        threads.setdefault(name, Counter())[entry] += 1
    return threads

def binary(env):
    """main.rs: each entry's Rust body behind the switch. The unmodified
    binary tests reach parse_app_target and operation; main is reached by
    running the binary once on a usage error."""
    main = tool/"src/main.rs"
    adapter = main.read_text()
    original = (reference/"main.rs").read_text()
    text, seeds, identical = seeded(adapter[:adapter.index("#[cfg(test)]")], original[:original.index("#[cfg(test)]")],
                                    "exact_apple_tool::diag_seed")
    bindings = traced()
    run_env = dict(env, DIAG_ROOT=str(work), DIAG_BINDINGS=str(bindings), DIAG_PROBE_ONLY="1")
    run_env.pop("EXACT_HOURLY_SWIFT_CACHE", None)
    try:
        main.write_text(text + adapter[adapter.index("#[cfg(test)]"):])
        cmd = ["cargo", "build", "--offline", "--locked", "-p", "exact-apple-tool", "--bin", "exact-apple-tool", "--message-format=json"]
        r = subprocess.run(cmd, cwd=tree, capture_output=True, text=True, env=run_env)
        if r.returncode:
            raise RuntimeError("seeded main.rs failed to build:\n" + "\n".join(errors(r.stdout))[:6000])
        exe, = [v["executable"] for v in map(json.loads, r.stdout.splitlines()) if v.get("executable")]

        def trace(seed):
            path = work/f"entries-bin-{seed or 'none'}.tsv"
            saved = os.environ.get("DIAG_RUST_SEED")
            if seed:
                os.environ["DIAG_RUST_SEED"] = seed
            try:
                result = test("exact-apple-tool", ["--bin", "exact-apple-tool", "--", "--test-threads=1"],
                              f"entries-bin-{seed or 'none'}.log", bindings=bindings, trace=path)
            finally:
                os.environ.pop("DIAG_RUST_SEED", None)
                if saved is not None:
                    os.environ["DIAG_RUST_SEED"] = saved
            if result["status"]:
                raise RuntimeError(f"binary tests failed with seed {seed}: {result}")
            run = work/f"entries-main-{seed or 'none'}.tsv"
            run.unlink(missing_ok=True)
            e = dict(run_env, DIAG_TRACE=str(run))
            if seed:
                e["DIAG_RUST_SEED"] = seed
            c = subprocess.run([exe, "build", "mac", "hello"], cwd=tree, env=e, capture_output=True, text=True)
            if c.returncode != 2:
                raise RuntimeError(f"binary with seed {seed} exited {c.returncode}: {c.stderr[-800:]}")
            got = counts(path)
            got["process:main"] = sum(counts(run).values(), Counter())
            return got

        plain = trace(None)
        refused, survived = {}, []
        for s in seeds:
            got = trace(s)
            lost = {t: sorted(plain[t] - got.get(t, Counter())) for t in plain if got.get(t, Counter()) != plain[t]}
            if lost:
                refused[s] = lost
            else:
                survived.append(s)
            print("main.rs entry seed", s, "refused" if lost else "SURVIVED", flush=True)
    finally:
        main.write_text(adapter)
    if survived:
        raise RuntimeError(f"main.rs entries answered as Rust without the check noticing: {survived}")
    return seeds, identical, refused

def check(env):
    """Build the driver once with every seed, then run it per seed."""
    src = tool/"src"
    keys = {"lib.rs": None, "failure.rs": None}
    seeds, identical = [], []
    try:
        for name in keys:
            adapter = (src/name).read_text()
            original = (reference/name).read_text()
            switch = "crate::diag_seed" if name == "failure.rs" else "diag_seed"
            text, s, i = seeded(adapter, original[:original.index("#[cfg(test)]")], switch)
            (src/name).write_text(text)
            seeds += s
            identical += i
        (tool/"examples/diag_entries.rs").write_text((base/"entries.rs").read_text())
        fake = work/"fake-cargo"
        fake.mkdir(exist_ok=True)
        (fake/"cargo").write_text(
            '#!/bin/sh\nmkdir -p target/skelios\n'
            'printf \'%s\' \'{"result":"pass","findings":[],"artifacts":[]}\' > target/skelios/qualification-envelope.json\n')
        (fake/"cargo").chmod(0o755)
        run_env = dict(env, DIAG_ROOT=str(work), DIAG_BINDINGS=str(traced()), DIAG_PROBE_ONLY="1")
        run_env.pop("EXACT_HOURLY_SWIFT_CACHE", None)
        cmd = ["cargo", "build", "--offline", "--locked", "-p", "exact-apple-tool", "--example", "diag_entries", "--message-format=json"]
        r = subprocess.run(cmd, cwd=tree, capture_output=True, text=True, env=run_env)
        if r.returncode:
            raise RuntimeError("seeded entries failed to build:\n" + "\n".join(errors(r.stdout))[:6000])
        exe, = [v["executable"] for v in map(json.loads, r.stdout.splitlines()) if v.get("executable")]
    finally:
        install()

    def trace(seed):
        path = work/f"entries-{seed or 'none'}.tsv"
        path.unlink(missing_ok=True)
        e = dict(run_env, DIAG_TRACE=str(path))
        if seed:
            e["DIAG_RUST_SEED"] = seed
        c = subprocess.run([exe, str(fake)], cwd=tree, env=e, capture_output=True, text=True)
        if c.returncode:
            raise RuntimeError(f"entries driver failed with seed {seed}: {c.stderr[-1500:]}")
        return counts(path)

    plain = trace(None)
    unreached = [s for s in seeds if not plain.get(f"entry:{s}") and s not in ("build_request_from", "target")]
    if unreached:
        raise RuntimeError(f"the driver's entries reached no K: {unreached}")
    refused, survived = {}, []
    # A private entry runs inside the public one that calls it.
    host = {"build_request_from": "build_request", "target": "build_request"}
    for s in seeds:
        thread = f"entry:{host.get(s, s)}"
        got = trace(s)
        if got.get(thread, Counter()) == plain.get(thread, Counter()):
            survived.append(s)
        else:
            lost = plain.get(thread, Counter()) - got.get(thread, Counter())
            refused[s] = sorted(lost)
        print("entry seed", s, "refused" if s in refused else "SURVIVED", refused.get(s, ""), flush=True)
    if survived:
        raise RuntimeError(f"adapter entries answered as Rust without the check noticing: {survived}")
    main_seeds, main_identical, main_refused = binary(env)
    return dict(command=" ".join(cmd), entries=len(seeds) + len(identical) + len(main_seeds) + len(main_identical),
                refused=len(refused) + len(main_refused), identical=identical + main_identical,
                seeds=refused, main=main_refused)
