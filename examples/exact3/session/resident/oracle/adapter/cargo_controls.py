"""Exercise the production adapter and the paired K mutations inside exact-session."""
import json
import os
from pathlib import Path
import re


def extra_tests(cases):
    root = Path("oracle/adapter")
    direct = (root/"probes.rs").read_text()
    owner = (root/"owner_probe.rs").read_text().replace("fn main()", "#[test]\nfn owner()")
    out = [(root/"live.rs").read_text(), """
#[test]
fn functions() {
    use resident_k::*;
    let row=ses_resident_mount(7,true,0,9).unwrap();
    assert_eq!(row.address,(7<<32)+1);
    assert_eq!(ses_resident_site(row.address).unwrap(),7);
    assert_eq!(ses_resident_use((7<<32)+2).unwrap(),1);
    assert_eq!(ses_resident_digest(0,b"").unwrap(),crate::digest(0,b""));
""",direct,"}\n","use resident_k::tickets::host;\n",owner]
    for i in range(1,len(cases)+1):
        out.append(f"""
#[test]
fn seed_{i}() {{
    use resident_k::controls::*;
    let answer = if std::env::var_os("RESIDENT_MUTANT").is_some() {{
        ses_audit_fault_{i}()
    }} else {{
        ses_audit_clean_{i}()
    }};
    assert_eq!(answer,Ok(true),"seed {i} disagrees");
}}
""")
    return "\nmod resident_checks {\n"+"\n".join(out)+"\n}\n"


def controls(tree, dest, run, report, expected, cases):
    tests = tree/"session/src/state_tests.rs"
    before = tests.read_bytes()
    prefix = "state::tests::resident_checks::"
    try:
        with tests.open("a") as f:
            f.write(extra_tests(cases))
        build = run("cargo","test","--offline","--locked","-p","exact-session","--lib",
                    "--no-run","--message-format=json",cwd=tree,check=False)
        msgs = [json.loads(line) for line in build.stdout.splitlines() if line.startswith("{")]
        if build.returncode:
            for m in msgs:
                if m.get("message",{}).get("level")=="error":
                    print(m["message"]["rendered"],flush=True)
            raise RuntimeError(build.stderr[-1400:])
        exe, = [m["executable"] for m in msgs if m.get("executable") and m["target"]["name"]=="exact_session"]
        def invoke(name, env=None):
            return run(exe, prefix+name,"--exact","--test-threads=1",cwd=tree,check=False,
                       env={**os.environ,**(env or {})},timeout=90)
        def reached():
            return {p.name for p in (dest/"hits").iterdir()}
        report["original_suite_hits"] = sorted(reached())
        live = ["consume_drain","consume_lookup","resize_and_read","payload_ticket","wrong_session_precedes_owner","registry_lifecycle"]
        for name in live:
            p=invoke(name)
            assert p.returncode==0 and "1 passed" in p.stdout,(name,p.stdout,p.stderr)
        hits = reached()
        report["live_controls"]=live
        report["reached_in_cargo"]=sorted(hits)
        report["unreached_in_cargo"]=sorted(expected-hits)
        assert hits == expected, (hits-expected,expected-hits)
        for name in ["functions","owner"]+["seed_"+str(i) for i in range(1,len(cases)+1)]:
            p=invoke(name)
            assert p.returncode==0 and "1 passed" in p.stdout,(name,p.stdout,p.stderr)
        def rejects(name,key,value,reason):
            p=invoke(name,{key:value})
            assert p.returncode and "1 failed" in p.stdout and reason in p.stdout+p.stderr, (name,key,value,p.stdout,p.stderr)
        registry = set(re.findall(r"^pub fn (ses_resident_\w+)\(",Path("registry.lsrk").read_text(),re.M))
        assert registry and registry <= expected
        report["registry_lifecycle_bindings"] = sorted(registry)
        for mode in ("skip","change"):
            refused=[]
            for binding in sorted(expected):
                name = "owner" if binding.startswith("tickets.") else "functions"
                if mode=="change":
                    name={"ses_resident_may_drain":"consume_drain","tickets.lookup":"consume_lookup"}.get(binding,name)
                if binding in registry: name="registry_lifecycle"
                reason = "lookup result must select membership" if name=="consume_lookup" else "assertion"
                rejects(name,"RESIDENT_FAULT",mode+"/"+binding,reason)
                refused.append(binding)
            report[mode+"_refused"]=refused
        rejects("payload_ticket","RESIDENT_BAD_KEY","1","held ticket differs from K index")
        report["bad_key_refused"]=True
        refused=[]
        for i,case in enumerate(cases,1):
            rejects("seed_"+str(i),"RESIDENT_MUTANT","1",f"seed {i} disagrees")
            refused.append(case)
        report["seed_controls_refused"]=refused
        print("Cargo negative controls",len(refused),"seeds,",len(expected),"skips and result changes",flush=True)
    finally:
        tests.write_bytes(before)
