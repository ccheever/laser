"""Test whether a changed K result reaches the caller, even after a successful call."""
from pathlib import Path
import json
import os
import re
import shutil
from runtime import hits


def challenge(run, entries, cmd, cwd):
    assert not {"PORT_CHANGE_ENTRY", "PORT_RETURN_STOCK"} & os.environ.keys()
    good = run(*cmd, cwd=cwd)
    assert set(entries) <= hits(good.stdout), sorted(set(entries)-hits(good.stdout))
    refused = {}
    for entry in entries:
        os.environ["PORT_CHANGE_ENTRY"] = entry
        try:
            changed = run(*cmd, cwd=cwd, allow=True)
            assert changed.returncode == 0, (entry,changed.stdout[-950:])
            os.environ["PORT_RETURN_STOCK"] = "1"
            fallback = run(*cmd, cwd=cwd, allow=True)
        finally:
            os.environ.pop("PORT_CHANGE_ENTRY")
            os.environ.pop("PORT_RETURN_STOCK",None)
        for test in (changed,fallback):
            assert entry in hits(test.stdout) and "@changed="+entry+"\n" in test.stdout, entry
        assert fallback.returncode and "@answer=stock" in fallback.stdout, entry
        assert "adapter hid a changed K output" in fallback.stdout, (entry,fallback.stdout[-500:])
        refused[entry] = fallback.returncode
    print("Refused stock answer after K",len(refused),"of",len(entries),flush=True)
    return refused


def answers(run, game, root, cfg, package):
    # Compile a separate test only after the unchanged Cargo suites. Each
    # process selects one fault in the instrumented build, leaving the
    # adapter and the reference bodies unchanged between the controls.
    path = Path("oracle")
    calls = set(re.findall(r"\bk::([a-z]\w*)\(", "\n".join(
        f.read_text() for f in (path/"adapter").rglob("*.rs"))))
    assert {n for n in calls if not n.startswith("got_apple_")} == set(cfg["entries"])
    crate = root/cfg["dir"]
    tests = crate/"tests"
    stock = tests/"reference"
    shutil.copytree(game/cfg["dir"]/"src",stock)
    preamble = '#![allow(dead_code, unused_imports)]\n#[path="reference/lib.rs"] mod stock;\n'
    preamble += 'use exact_game_'+cfg["name"].replace("-","_")+' as port;\n'
    source = (game/"os-text/tests/os_glyphs.rs").read_text().split("#[cfg(target_vendor = \"apple\")]\n#[test]")[0]
    preamble += 'use stock::decode;\nmod k { include!(env!("PORT_ABI")); }\n'
    # The private browser packet API is enabled only in unit tests.
    for side,folder in [("rust_web",stock),("port_web",crate/"src")]:
        web = (folder/"wasm_ffi.rs").read_text().split("#[cfg(test)]\nmod tests;")[0]
        web += (path/"web_answer.rs").read_text()
        (stock/(side+".rs")).write_text(web)
        preamble += f'#[path="reference/{side}.rs"] mod {side};\n'
    source = source.replace("//!","//").replace("#![forbid(unsafe_code)]","").replace("#[test]","")
    trial = source+"\n"+(path/"trial.rs").read_text()
    slug = "exact_game_"+cfg["name"].replace("-","_")
    for side in ["stock","port"]:
        preamble += "mod "+side+"_side {\n"+trial.replace(slug+"::","crate::"+side+"::")+"\n}\n"
    driver = preamble+(path/"answers.rs").read_text()+"""
#[test]
fn uses_answer() {check_answer(|| (rust_web::packet(),stock_side::trial()),|| (port_web::packet(),port_side::trial()))}
"""
    (tests/"port_answer.rs").write_text(driver)
    r = run("cargo","test","--no-run","--offline","--locked","-p",package,"--test","port_answer",
            "--message-format=json", cwd=root, allow=True)
    records = [json.loads(s) for s in r.stdout.splitlines() if s.startswith("{")]
    if r.returncode:
        for record in records:
            if record.get("reason")=="compiler-message" and record["message"]["level"]=="error":
                print(record["message"]["rendered"],flush=True)
        raise RuntimeError(r.stdout[-500:])
    binary, = [rec["executable"] for rec in records if rec.get("executable") and rec["target"]["name"]=="port_answer"]
    return challenge(run,cfg["entries"],[binary,"--exact","uses_answer","--nocapture"],tests.parent)
