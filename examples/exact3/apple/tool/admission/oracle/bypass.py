"""Probe each entry independently with an answer-preserving Rust bypass."""
from pathlib import Path
import json,os,re,subprocess as sp
from check import root,tree,work,tool,run,cargo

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
    altered=original
    tracing=glue
    entries={}
    for m in re.finditer(r'pub(?:\(crate\))? fn (\w+)\(([^)]*)\)[^{]+\{',original):
        name=m[1]
        args=','.join(a.split(':')[0].strip().lstrip('&') for a in m[2].split(','))
        entry='at_'+('ios_admission_refusal_sites' if name=='sites' else name)
        entries[name]=entry
        injection='if std::env::var("SKIP_ADMISSION").as_deref()==Ok("'+name+'"){return reference::'+name+'('+args+');}'
        altered=altered.replace(m[0],m[0]+injection)
        tracing,count=re.subn(r'(let st = unsafe \{ laser_'+entry+r'\(.*?;)',lambda k:k[1]+' eprintln!("CALLED '+entry+'");',tracing)
        assert count==1,entry
    assert len(entries)==7,entries
    try:
        module.write_text(altered+'\n#[cfg(test)] mod reference {\n'+reference+'\n}\n'+Path("oracle/adapter/probe.rs").read_text())
        binding.write_text(tracing)
        log,row=run("probe_build",cargo+["--lib","--no-run","--message-format=json"],3,tree)
        events=[json.loads(line) for line in log.splitlines() if line.startswith("{")]
        binary,=[event["executable"] for event in events if event.get("executable") and event["target"]["name"]=="exact_apple_tool"]
        for skip in ["",*entries]:
            log,row=run("probe_"+(skip or "all"),[binary,"--exact","admit::admission_route_probe","--nocapture"],3,tool,True,dict(os.environ,SKIP_ADMISSION=skip))
            assert "answers match" in log and "1 passed" in log
            observed={v:log.count("CALLED "+v+"\n") for v in entries.values()}
            assert {k for k,v in entries.items() if not observed[v]}==({skip} if skip else set()),observed
            row.update(calls=observed,bypassed=skip,passed=1,
                       command="SKIP_ADMISSION="+skip+" $TEST_BINARY --exact admit::admission_route_probe --nocapture")
    finally:
        module.write_text(original)
        binding.write_text(glue)
