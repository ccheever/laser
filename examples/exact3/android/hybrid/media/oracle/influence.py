"""Check sensitivity to K output, including after a successful call."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

sys.path.insert(0, str(Path.cwd() / "oracle"))
import check as c
import bridge

ORACLE = c.ROOT / "media/oracle"
WORK = c.WORK / "influence"
WORK.mkdir(exist_ok=True)
ABI = WORK / "abi"
ABI.mkdir(exist_ok=True)


def originals(pkg):
    """Enable stock substitution only in a dedicated negative-control binary."""
    src = pkg / "src"
    base = Path(os.environ["RUST_TREE"]) / "android/hybrid/src"
    with (src / "ah_loan.rs").open("a") as out:
        out.write("""
impl Live {
    pub fn snapshot(&self) -> std::collections::BTreeSet<u32> {
        self.0[1..1+self.0[0] as usize].iter().copied().collect()
    }
    pub fn replace(&mut self, values: std::collections::BTreeSet<u32>) {
        self.0.clear();
        self.0.push(values.len() as u32);
        self.0.extend(values);
    }
}
""")
    keys = set()
    for module, stem, ty in [("video", "video", "Video"), ("vectors", "vector", "Vector"),
                             ("transforms", "transform", "Transform")]:
        ref = (base / (module + ".rs")).read_text()
        path = src / (module + ".rs")
        body = path.read_text()
        enc, dec = f"encode_{stem}_tail", f"decode_{stem}_tail"
        ek, dk = ("ah_" + module + "_" + n for n in (enc, dec))
        keys.update([ek, dk])
        live = "live_videos" if module == "video" else "live_" + module
        extra = "host_dark, ignore_colour_scope," if module == "vectors" else ""
        start = body.index("{", body.index("fn " + enc + "(")) + 1
        end = body.index("\n}", start)
        body = body[:start] + f"""
    let old_len = buf.len();
    let before = crate::substitute("{ek}").then(|| {live}.snapshot());
""" + body[start:end] + f"""
    if let Some(mut old) = before {{
        buf.truncate(old_len);
        stock_encode(buf,whole,rev,snapshot,node_entries,{extra}&mut old);
        {live}.replace(old);
    }}""" + body[end:]
        body = body.replace(f"pub fn {dec}(", f"""
pub fn {dec}(s:&[u8])->Option<{ty}Tail> {{
    let answer = installed_decode(s);
    if crate::substitute("{dk}") || crate::substitute("ah_media_window") {{ stock_decode(s) }} else {{ answer }}
}}
fn installed_decode(""", 1)
        if module == "vectors":
            ref = (ref[ref.index("fn find_svg_root"):ref.index("/// Decoded ", ref.index("fn find_svg_root"))]
                   + ref[ref.index("/// Decode an "):])
        else:
            ref = ref[ref.index("pub(crate) fn " + enc):]
        if module == "transforms":
            key = "ah_transforms_press_or_external_href"
            keys.add(key)
            ref = ref.replace("fn press_or_external_href(", "fn stock_href(")
            # K issued its first request. No engine effect has run yet.
            hook = "response = match op {"
            assert body.count(hook) == 1
            body = body.replace(hook, f"""if crate::substitute("{key}") {{
                return self.stock_href(revision,node,generation,now_ms);
            }}
            """ + hook)
        ref = ref.replace("fn " + enc + "(", "fn stock_encode(")
        ref = ref.replace("fn " + dec + "(", "fn stock_decode(")
        path.write_text(body + "\n" + ref)
    path = src / "symbols.rs"
    ref = (base / "symbols.rs").read_text()
    body = path.read_text().replace("pub fn encode_symbol(", "fn installed_symbol(")
    body += "\n" + ref[ref.index("use exact_schema"):ref.index("/// Wire prefix")]
    body += ref[ref.index("pub fn encode_symbol("):].replace("fn encode_symbol(", "fn stock_symbol(")
    body += """
pub fn encode_symbol(s: &str) -> Option<String> {
    let v = installed_symbol(s);
    if crate::substitute("ah_symbols_encode_symbol") { stock_symbol(s) } else { v }
}
"""
    path.write_text(body)
    return keys | {"ah_symbols_encode_symbol", "ah_media_window"}


# These helpers have no standalone Rust body. Use the original BTreeSet
# operations and a host allocation model only in the substitution build.
HELPERS = {
    "ah_live_reset": ("bank[0]=old;", "bank[0]=0; out_ret=true;"),
    "ah_live_publish": ("bank[0]=0;", """
        let ids = ids.iter().zip(flags).filter(|(_, f)| **f & 1 != 0)
            .map(|(id,_)| *id).collect::<std::collections::BTreeSet<_>>();
        bank[0]=ids.len() as u32;
        for (slot,id) in bank[1..].iter_mut().zip(ids) { *slot=id; }
        out_ret=true;"""),
    "ah_live_has": ("out_ret=!out_ret;", """
        out_ret=bank[1..1+bank[0] as usize].iter().copied()
            .collect::<std::collections::BTreeSet<_>>().contains(&id);"""),
    "ah_live_index": ("out_ret=0;", """
        let old=&bank[1..1+bank[0] as usize];
        let union=old.iter().chain(keys).copied().collect::<std::collections::BTreeSet<_>>();
        out_ret=(union.len() as u64)<<32 | old.len() as u64;
        for (slot,id) in dst.iter_mut().zip(union.into_iter().chain(old.iter().copied())) {
            *slot=id;
        }"""),
    "ah_media_reserve": ("out_ret=0;", """
        out_ret=match tag {
            1=>3+n/2,
            2=>u32::try_from(4*n as u64+edges as u64+1).unwrap_or(0),
            3 if n==0=>128,
            4 if n==0=>1024,
            3|4 if n!=u32::MAX=>n.saturating_mul(2),
            _=>0,
        };"""),
}


OWNERS = ("vectors", "transforms", "video")
MEMBERSHIP = ("ah_live_index", "ah_live_publish")


def challenge(entries, stock):
    path = ABI / "switch.rs"
    body = path.read_text()
    assert set(entries) == stock | set(HELPERS)
    for name in entries:
        at = body.index("{", body.index("pub fn " + name + "(")) + 1
        if name in MEMBERSHIP:
            skip = entries[name][0]
            body = body[:at] + f"""
    if std::env::var("AH_WATCH").as_deref()==Ok("{name}") {{
        eprintln!("membership call {name}");
        if std::env::var_os("AH_OMIT").is_some() {{ return Ok({skip}); }}
    }}""" + body[at:]
        if name == "ah_live_reset":
            body = body[:at] + "\n    let old=bank[0];" + body[at:]
        pos = body.index("Ok(out_ret)", at)
        assert f"laser_{name}(" in body[at:pos] and "LaserError::from_status(st)?;" in body[at:pos]
        edit, repair = HELPERS.get(name, ("out_ret=0;", ""))
        if name == "ah_media_window":
            edit = "out_ret=u32::MAX;"
        if repair:
            repair = f'if crate::substitute("{name}") {{ {repair} }}'
        body = body[:pos] + f"""
    if std::env::var("AH_CHALLENGE").as_deref()==Ok("{name}") {{
        eprintln!("K returned {name}");
        {edit}
    }}
    {repair}
    """ + body[pos:]
    path.write_text(body)


def run(pkg, bins, name, entry, env, change, stock, owner=None, omit=False):
    _, target, case = entry
    opts = dict(env, AH_CHALLENGE=name if change else "", AH_STOCK=name if stock else "")
    opts.pop("AH_OMIT", None)
    opts["AH_WATCH"] = name if owner else ""
    if omit:
        opts["AH_OMIT"] = "1"
    cmd = [bins[target], case, "--nocapture"]
    p = subprocess.run(cmd, cwd=pkg, env=opts, text=True, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT)
    label = f"{owner}-{name}" if owner else name
    suffix = "skip" if omit else f"{int(change)}{int(stock)}"
    (WORK / f"{label}-{suffix}.log").write_text(p.stdout)
    if owner:
        hits = p.stdout.count("membership call " + name)
        assert hits > 0, (label, p.stdout[-500:])
        if not p.returncode:
            assert hits == 2, (label, hits)
    assert ("K returned " + name in p.stdout) == change, name
    assert ("Rust substitute " + name in p.stdout) == stock, name
    counts = re.search(r"test result: (ok|FAILED)\. (\d+) passed; (\d+) failed;", p.stdout)
    assert counts and int(counts[2]) + int(counts[3]) == 1, (name, p.stdout[-500:])
    assert (p.returncode == 0) == (counts[1] == "ok")
    return p.returncode == 0


def main():
    tree = c.workspace()
    pkg = tree / "android/hybrid"
    (ABI / "hybrid.rs").write_bytes((c.WORK / "abi/hybrid.rs").read_bytes())
    entries = bridge.install(c.ROOT, pkg, ["media"], WORK)
    with (pkg / "src/lib.rs").open("a") as out:
        out.write("""
fn substitute(name:&str)->bool {
    if std::env::var("AH_STOCK").as_deref()==Ok(name) {
        eprintln!("Rust substitute {name}");
        return true;
    }
    false
}
""")
        out.write((ORACLE / "index_tests.rs").read_text())
        out.write("\n#[cfg(test)] mod membership {\n" + (ORACLE / "membership.rs").read_text() + "\n}\n")
    stock = originals(pkg)
    challenge(entries, stock)
    focus = sys.argv[1:2]
    assert not focus or focus[0] in OWNERS
    tests = [] if focus else sorted({t for _, t, _ in entries.values()} - {"exact_android"})
    cmd = ["cargo", "test", "--offline", "--locked", "-p", "exact-android",
           *c.FEATURES, "--lib", *[x for t in tests for x in ("--test", t)],
           "--no-run", "--message-format=json"]
    env = dict(os.environ, RUSTFLAGS=c.FLAGS, RUST_TEST_THREADS="1",
               AH_ABI=str(ABI), AH_ADAPTER=str(c.WORK))
    artifacts = c.run(cmd, tree, env=env)
    bins = {a["target"]["name"]: a["executable"] for a in map(json.loads, artifacts.splitlines())
            if a.get("executable") and a["profile"]["test"]}
    def verify(name, entry, owner=None):
        def sensitive(replace):
            plain = run(pkg, bins, name, entry, env, False, replace, owner)
            challenged = run(pkg, bins, name, entry, env, True, replace, owner)
            assert plain, (name, owner, replace)
            return not challenged
        assert sensitive(False), f"{owner} does not use {name}'s answer"
        assert not sensitive(True), f"substitution still depends on {name}"
        if owner:
            assert not run(pkg, bins, name, entry, env, False, False, owner, omit=True)
        print("refused substituted answer", owner or "media", name, flush=True)

    membership = {}
    for owner in focus or OWNERS:
        case = f"membership::ah_{owner}_membership"
        for name in MEMBERSHIP:
            verify(name, (None, "exact_android", case), owner)
        membership[owner] = dict(case=case, skipped=list(MEMBERSHIP),
                                 substituted=list(MEMBERSHIP), frames=["patch", "whole"])
    if focus:
        c.release_workspace()
        return
    refused = {}
    for name, entry in entries.items():
        verify(name, entry)
        refused[name] = dict(target=entry[1], case=entry[2],
                             answer="original body" if name in stock else "Rust helper model")
    c.release_workspace()
    c.LOG.append("test binary CASE --nocapture with AH_CHALLENGE and AH_STOCK independently off/on for each entry")
    c.LOG.append("test binary membership::ah_OWNER_membership --nocapture with AH_WATCH=HELPER and AH_OMIT, AH_CHALLENGE or AH_STOCK")
    (WORK / "result.json").write_text(json.dumps(dict(commands=c.LOG, refused=refused, membership=membership,
                                             entries=len(entries)), indent=2) + "\n")


if __name__ == "__main__":
    main()
