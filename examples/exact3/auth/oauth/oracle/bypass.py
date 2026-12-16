"""Check each adapter entry independently with one runtime bypass at a time."""
import os, re, subprocess
from pathlib import Path as P

def check(abi, crate, ws, cargo, run, section, reference):
    import entries
    overlay=entries.verify(crate/"src")
    # Compile the switches into a scratch copy of the generated FFI. Normal
    # runs use the untouched generated file. A switch returns a well-typed
    # value without calling K or populating any output buffers.
    original=abi/"oauth.rs"
    saved=original.read_text()
    pattern=r"(?m)^pub fn (oa_\w+)\([^\n]+\) -> Result<[^\n]+\{"
    code="\n".join(p.read_text() for p in P("oracle/adapter").glob("*.rs"))
    functions=set(re.findall(r"ffi::(oa_\w+)",code))
    def instrument(match):
        f=match[1]
        if f not in functions: return match[0]
        value={"oa_expiry":"23","oa_http_result":"20","oa_revision":"2","oa_open":"4"}.get(f,"Default::default()")
        return match[0]+f'\n    if std::env::var("OA_SKIP").as_deref()==Ok("{f}") {{ return Ok({value}); }}'
    # Prefer a small, unchanged test that inspects the specific operation.
    filters={
        "oa_standing":"seeded_another_stores_later_turn_discards_the_answer",
        "oa_key":"seeded_replacement_identity_cannot_project_either_committed_credential",
        "oa_tag":"seeded_out_of_range_disk_expiry_is_corrupt",
        "oa_account_key":"account_identity_has_canonical_length_prefixed_bytes",
        "oa_step":"seeded_skips_state_check",
        "oa_secret_error":"locked_keychain_defers_without_clearing_session",
        "oa_http_result":"a_refresh_rotates_the_pair_and_keeps_the_login",
        "oa_post_window":"a_refresh_rotates_the_pair_and_keeps_the_login",
        "oa_post_plan":"a_refresh_rotates_the_pair_and_keeps_the_login",
        "oa_stamp":"header_refuses_access_at_expiry_after_relaunch",
        "oa_refusal":"seeded_an_array_naming_invalid_grant_signs_out",
    }
    # Reproduce the two plausible Rust substitutes from the independent audit.
    substitutes={
        "callback_scheme": ("return raw.split_once(':').map(|(scheme,_)| scheme.to_ascii_lowercase()).ok_or(invalid(4));","public_probe"),
        "refusal": ("return AuthError::TokenHttp(status);","only_invalid_grant_signs_out_and_any_other_refusal_keeps_the_token"),
    }
    probe=crate/"tests/adapter_probe.rs"
    assert not probe.exists()
    probe.write_text(P("oracle/detached.rs").read_text().replace("fn main()", "#[test]\nfn public_probe()"))
    # The unmodified suite already passed. Count public entry points in
    # a separate instrumented scratch build, including the public probe.
    recorded={}
    expected=[]
    try:
        for path in sorted(P("oracle/adapter").glob("*.rs")):
            if path.name=="build.rs": continue
            dest=crate/"src"/path.name
            recorded[dest]=dest.read_text()
            def mark(match):
                line=recorded[dest].count("\n",0,match.start())+1
                key=f"{path.name}:{line}:{match[1]}"
                expected.append(key)
                fault=""
                if match[1] in substitutes:
                    fault=f' if std::env::var("OA_REPLACE").as_deref()==Ok("{match[1]}") {{ {substitutes[match[1]][0]} }} '
                return match[0]+f' eprintln!("OA_ENTRY {key}"); '+fault
            dest.write_text(re.sub(r"pub fn (\w+)\([^{]+?\{",mark,recorded[dest]))
        calls=run("cargo","test",*cargo,"-p","exact-apple-auth","--tests","--","--nocapture","--test-threads=1",cwd=ws)
        missed=[key for key in expected if "OA_ENTRY "+key not in calls]
        assert expected and not missed,missed
        section["public_entries"]=expected
        section["reference_entry_controls"]=entries.controls(overlay,reference,calls)
        original.write_text(re.sub(pattern,instrument,saved))
        # Cargo emits paths to the actual test harnesses under this toolchain.
        import json
        log=run("cargo","test",*cargo,"--tests","--no-run","--message-format=json",cwd=ws)
        bins=[]
        for line in log.splitlines():
            if not line.startswith("{"): continue
            obj=json.loads(line)
            if obj.get("executable") and obj.get("profile",{}).get("test"):
                bins.append(obj["executable"])
        assert bins
        tests={}
        for exe in bins:
            names=subprocess.check_output([exe,"--list"],text=True,cwd=ws)
            for case in re.findall(r"^(.+): test$",names,re.M): tests[case]=exe
        def control(f,suffix,variable):

            case,=[name for name in tests if name.endswith(suffix)]
            cmd=[tests[case],case,"--exact"]
            for skip in ("",f):
                result=subprocess.run(cmd,env={**os.environ,"OA_SKIP":"","OA_REPLACE":"",variable:skip},cwd=ws,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=60)
                required="1 failed" if skip else "1 passed"
                assert required in result.stdout and bool(result.returncode)==bool(skip),(f,case,result.stdout[-1000:])
            print(variable,"refused",f,case,flush=True)
            return case
        rejected={f:control(f,filters.get(f,"public_probe"),"OA_SKIP") for f in sorted(functions)}
        section["adapter_replacements"]={f:control(f,suffix,"OA_REPLACE") for f,(_,suffix) in substitutes.items()}
        section["bypasses"]=rejected
        section["bypass_rejected"]=set(rejected)==functions
    finally:
        for dest,text in recorded.items(): dest.write_text(text)
        original.write_text(saved)
        probe.unlink()
