"""Perturb real K replies inside the compiled delivery overlay, after the stock tests."""
from pathlib import Path
import re
PROBES={
    "directory": {
        "del_leaf": '''
        for (kind, expected) in [(io::ErrorKind::NotADirectory,true),
                                 (io::ErrorKind::InvalidData,true),(io::ErrorKind::Other,false)] {
            delivery_k::challenge("del_leaf",expected,||is_leaf(&kind.into()));
        }'''},
    "assets": {
        "del_seek": '''
        for (distance, expected) in [(-10,true),(-11,false)] {
            delivery_k::challenge("del_seek",expected,||{
                let mut a=Asset{data:vec![0;10],position:[10]};
                std::io::Seek::seek(&mut a,std::io::SeekFrom::Current(distance)).is_ok()
            });
        }'''},
    "collection": {
        "del_checkpoint_equal": '''
        for epoch in [1,2] {
            let a=RetentionCheckpoint{activation:1,..Default::default()};
            let b=RetentionCheckpoint{activation:epoch,..Default::default()};
            delivery_k::challenge("del_checkpoint_equal",epoch==1,||a==b);
        }'''},
    "lib": {
        "del_path": '''
        for (name,expected) in [("p/q",true),("..",false)] {
            delivery_k::challenge("del_path",expected,||check_asset_path(name).is_ok());
        }'''},
    "evolution": {
        "del_range_valid": '''
        for lo in [0,1] {
            delivery_k::challenge("del_range_valid",lo==1,||VersionRange::new(lo,1).is_valid());
        }'''},
    "faults": {
        "del_tag": '''
        for (name,expected) in [("frame",true),("TOKEN",false)] {
            delivery_k::challenge("del_tag",expected,||validate_telemetry_tag_key(name).is_ok());
        }'''},
}
NAMES={name for group in PROBES.values() for name in group}

def challenge(run,work,env,wrapper,bins):
    from sites import binaries
    dst=work/"overlay"
    sources={}
    integration=dst/"delivery/tests/audit_sites.rs"
    extra=dict(re.findall(r"^// module (\w+)\n(.*?)(?=^// module |\Z)",
              Path(__file__).with_name("site_tests.rs").read_text(),re.M|re.S))
    host=(integration.parent/"host.rs").read_text()
    assert not integration.exists()
    try:
        # Keep the existing fixture helpers, omit the original tests.
        integration.write_text(host[:host.index("    fn metadata(")]+extra.pop("integration"))
        for module in sorted(extra.keys()|PROBES.keys()):
            path=dst/"delivery/src"/(module+".rs")
            sources[path]=path.read_bytes()
            with path.open("a") as out:
                out.write("\n"+extra.get(module,""))
                for name,body in PROBES.get(module,{}).items():
                    out.write(f"\n#[test]\nfn audit_reply_{name}() {{\n{body}\n}}\n")
        env=dict(env,RUSTC_WORKSPACE_WRAPPER=wrapper(work))
        env.pop("DELIVERY_HITS",None)
        log=run("cargo","test","--offline","--locked","-p","exact-delivery","--lib","--test","audit_sites",
                "audit_reply_","--","--test-threads=1",env=env,cwd=dst)
        (work/"responses.log").write_text(log)
        passed=sorted(re.findall(r"^test (?:\w+::)*audit_reply_(\w+) \.\.\. ok$",log,re.M))
        assert NAMES.issubset(passed) and len(passed)==len(NAMES)+len(extra)+1,(passed,log)
        binaries_extra=binaries(run,dst,env,True)
        bins.update({k:v for k,v in binaries_extra.items() if "audit_reply_" in k})
        print("inverted replies observed",sorted(NAMES),"supplemental",len(passed)-len(NAMES),flush=True)
        return sorted(NAMES)
    finally:
        integration.unlink(missing_ok=True)
        for path, data in sources.items():
            path.write_bytes(data)
