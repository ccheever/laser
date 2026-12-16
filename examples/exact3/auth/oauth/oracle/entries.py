"""Compare the implementation that actually served each public call.

A Rust answer can be indistinguishable from the K answer by value. Exercise
the same provenance gate on both compiled implementations, in addition to
the binding skips and the deliberately inaccurate Rust substitutes.
"""
from collections import Counter
from pathlib import Path as P
import hashlib, json, re

pattern = re.compile(r"pub fn (\w+)\([^{]+?\{")
def inventory(src):
    entries = {}
    for file in sorted(P("oracle/adapter").glob("*.rs")):
        if file.name == "build.rs":
            continue
        body = (src/file.name).read_text()
        occurrences = Counter()
        for m in pattern.finditer(body):
            name = m[1]
            occurrences[name] += 1
            key = f"{file.name}:{name}:{occurrences[name]}"
            line = body.count("\n", 0, m.start()) + 1
            entries[key] = f"{file.name}:{line}:{name}"
    return entries

def fingerprints(src):
    return {f.name:hashlib.sha256((src/f.name).read_bytes()).hexdigest()
            for f in sorted(P("oracle/adapter").glob("*.rs")) if f.name!="build.rs"}

def verify(src):
    expected = json.loads(P("oracle/adapter-sha256.json").read_text())
    assert fingerprints(src)==expected, "unreviewed adapter source"
    return inventory(src)

def reference(crate, ws, cargo, run):
    # The stock tests ran without instrumentation first. Mark the original
    # public implementations only in this additional scratch build.
    src = crate/"src"
    entries = inventory(src)
    assert set(entries)==set(verify(P("oracle/adapter")))
    saved = {}
    probe = crate/"tests/adapter_probe.rs"
    assert not probe.exists()
    try:
        probe.write_text(P("oracle/detached.rs").read_text().replace("fn main()", "#[test]\nfn public_probe()"))
        for name in fingerprints(src):
            path = src/name
            body = saved[path] = path.read_text()
            def mark(m):
                line = body.count("\n",0,m.start())+1
                return m[0]+f' eprintln!("OA_RUST {name}:{line}:{m[1]}"); '
            path.write_text(pattern.sub(mark,body))
        calls = run("cargo","test",*cargo,"-p","exact-apple-auth","--tests","--","--nocapture","--test-threads=1",cwd=ws)
        markers = set(re.findall(r"OA_RUST (\w+\.rs:\d+:\w+)", calls))
        assert set(entries.values())==markers, set(entries.values())-markers
        return entries, calls
    finally:
        for path, body in saved.items():
            path.write_text(body)
        probe.unlink()

def controls(overlay, stock, calls):
    # Each compiled implementation has already passed the same named
    # tests. Inspect actual trace output per entry, without deducing
    # provenance from the value of the returned OAuth result.
    reference, rust_calls = stock
    assert set(overlay)==set(reference)
    def accepted(key, log):
        return ("OA_ENTRY "+overlay[key]+"\n" in log
                and "OA_RUST "+reference[key]+"\n" not in log)
    rejected = {}
    for key in overlay:
        assert accepted(key, calls), key
        assert "OA_RUST "+reference[key]+"\n" in rust_calls, key
        assert not accepted(key, rust_calls), key
        rejected[key] = reference[key]
    return rejected
