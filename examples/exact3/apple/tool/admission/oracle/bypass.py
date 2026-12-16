"""Probe each entry independently with an answer-preserving Rust bypass."""
from pathlib import Path
import json,os,re
from check import root,tree,work,tool,run,cargo,evidence

def exercise():
    module=tool/"src/admit.rs"
    binding=work/"abi/apple_tool.rs"
    original=module.read_text()
    glue=binding.read_text()
    src=(Path(os.environ["RUST_TREE"])/"apple/tool/src/admit.rs").read_text()
    # Use the same refusal representation in the separate test-only reference.
    reference=src[src.index('use exact_core_plan'):src.index("/// One structured")]
    reference+='use super::IosAdmissionRefusal;\n'
    body=src[src.index('    pub fn sites('):src.index('/// Maps well-known')].strip()
    body=body[:body.rindex('}')].replace('&self','item:&IosAdmissionRefusal').replace("self.","item.")
    reference+=body+src[src.index("pub fn format_refusal_guidance"):src.index("#[cfg(test)]")]
    cases=(tool/"tests/scene_admission/cases.rs").read_text()
    build=cases[cases.index("    let mut text = FIXTURE"):cases.index('    let path = dir.join("app.contract");')]
    probe=Path("oracle/adapter/probe.rs").read_text()
    probe+='''
#[cfg(test)]
fn scene_text(keep:&[&str],retained:usize,cold_light:bool,routes:&str,scroll:bool)->String {
    const FIXTURE:&str=include_str!("../tests/scene_admission/app.contract");
'''+build+'\ntext\n}\n'
    # Perturb only successful returns, after the real foreign call. Each
    # perturbation is a well-formed result, distinct on the probe input.
    change={
        "sites":"if out_ret>0 { pairs[0]^=1; }",
        "format_refusal_guidance":"if out_ret>0 { dst[0]^=1; }",
        "ios_links":"out_ret^=2;",
        "admit_ios_plan":"if out_ret>0 {out_ret=0;}",
        "check_ios_plan":"if out_ret>0 {out_ret=0;}",
        "bar_menu_nodes":"if out_ret>=0 {dst[..4].fill(0);out_ret=4;}",
        "product_refusals":"if out_ret>=0 {dst[..5].copy_from_slice(&[1,0,0,0,88]);out_ret=5;}",
    }
    entries={}
    tracing=glue
    altered=original
    for m in re.finditer(r'(?m)^([ \t]*)pub(?:\(crate\))? fn (\w+)\(([^)]*)\)[^{]+\{',original):
        name=m[2]
        args=','.join(a.split(':')[0].strip().lstrip('&') for a in m[3].split(','))
        entry='at_'+('ios_admission_refusal_sites' if name=='sites' else name)
        entries[name]=entry
        end=original.index('\n'+m[1]+'}',m.end())
        body=original[m.end():end]
        call='reference::'+name+'('+args+')'
        injected=f'''
    if std::env::var("SKIP_ADMISSION").as_deref()==Ok("{name}"){{return {call};}}
    let answer=(||{{{body}
    }})();
    if option_env!("DISCARD_ADMISSION")==Some("{name}"){{return {call};}}
    answer'''
        altered=altered.replace(m[0]+body,m[0]+injected)
        trace=f'''
    eprintln!("CALLED {entry}");
    if std::env::var("ALTER_ADMISSION").as_deref()==Ok("{name}"){{{change[name]}}}'''
        tracing,count=re.subn(r'(let st = unsafe \{ laser_'+entry+r'\(.*?;)',lambda k:k[1]+trace,tracing)
        assert count==1,entry
    assert set(entries)==set(change),entries

    def compile_test(discard):
        log,row=run("probe_build_"+(discard or "normal"),cargo+["--lib","--no-run","--message-format=json"],3,tree,
                    env=dict(os.environ,DISCARD_ADMISSION=discard))
        row["discard"]=discard
        events=[json.loads(line) for line in log.splitlines() if line.startswith("{")]
        binary,=[event["executable"] for event in events if event.get("executable") and event["target"]["name"]=="exact_apple_tool"]
        return binary

    def route(mode,name="",binary=None):
        skip=name if mode=="skip" else ""
        refused=mode in ("skip","discard")
        log,row=run("probe_"+mode+"_"+name,[binary,"--exact","admit::admission_route_probe","--nocapture"],3,tool,
                    not refused,dict(os.environ,SKIP_ADMISSION=skip,ALTER_ADMISSION=name))
        called=set(re.findall(r"^CALLED (\w+)$",log,re.M))
        if refused:
            assert "test result: FAILED" in log and "IGNORED "+name in log, row
            assert (entries[name] in called)==(mode=="discard"),row
        else:
            assert "answers match" in log and { *entries }==set(re.findall(r"^CHECKED (\w+)$",log,re.M))
            assert called==set(entries.values()),called
        row.update(calls=sorted(called),altered=name,mode=mode,refused=refused,
                   command="$TEST_BINARY --exact admit::admission_route_probe --nocapture")
        return row
    try:
        module.write_text(altered+'\n#[cfg(test)] mod reference {\n'+reference+'\n}\n'+probe)
        binding.write_text(tracing)
        binary=compile_test("")
        route("baseline",binary=binary)
        log,row=run("boundaries",[binary,"--exact","admit::admission_boundary_probe"],3,tool)
        assert "test admit::admission_boundary_probe ... ok" in log
        row["command"]="$TEST_BINARY --exact admit::admission_boundary_probe"
        for name in entries:
            route("alter",name,binary)
            route("skip",name,binary)
        for name in entries:
            route("discard",name,compile_test(name))
        result=dict(entries=len(entries))
        for mode in ("skip","discard"):
            result[mode+"_refused"]=sum(r.get("mode")==mode and r["refused"] for r in evidence["checks"])
            assert result[mode+"_refused"]==len(entries)
        evidence["routing"]=result
        print("routing",result,flush=True)
    finally:
        module.write_text(original)
        binding.write_text(glue)
