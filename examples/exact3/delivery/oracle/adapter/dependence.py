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
        use std::io::{Cursor, Seek, SeekFrom::*};
        // Challenge each arm separately, even when it shares a call site.
        for (at,op) in [(7,End(-10)),(7,End(-11)),(7,End(0)),(7,End(2)),
                        (7,End(i64::MIN)),(7,End(i64::MAX)),(10,Current(-10)),
                        (10,Current(-11)),(u64::MAX,Current(1)),(2,Start(0)),
                        (0,Start(u64::MAX))] {
            let mut reference=Cursor::new([0u8;10]);
            reference.set_position(at);
            let want=reference.seek(op);
            let accepted=want.is_ok();
            let mut actual=Asset{data:vec![0;10],position:[at]};
            let got=actual.seek(op);
            let result=|r:std::io::Result<u64>| r.map_err(|e|(e.kind(),e.to_string()));
            assert_eq!(result(got),result(want));
            assert_eq!(actual.position[0],reference.position(),"{at} {op:?}");
            delivery_k::challenge("del_seek",accepted,||{
                let mut a=Asset{data:vec![0;10],position:[at]};
                a.seek(op).is_ok()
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
    supplemental=sum(body.count("#[test]") for body in extra.values())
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
        seek=work/"seek-counts.json"
        seek.unlink(missing_ok=True)
        env=dict(env,RUSTC_WORKSPACE_WRAPPER=wrapper(work),DELIVERY_SEEK_COUNTS=str(seek))
        env.pop("DELIVERY_HITS",None)
        log=run("cargo","test","--offline","--locked","-p","exact-delivery","--lib","--test","audit_sites",
                "audit_reply_","--","--test-threads=1",env=env,cwd=dst)
        (work/"responses.log").write_text(log)
        passed=sorted(re.findall(r"^test (?:\w+::)*audit_reply_(\w+) \.\.\. ok$",log,re.M))
        assert NAMES.issubset(passed) and len(passed)==len(NAMES)+supplemental,(passed,log)
        binaries_extra=binaries(run,dst,env,True)
        bins.update({k:v for k,v in binaries_extra.items() if "audit_reply_" in k})
        print("inverted replies observed",sorted(NAMES),"supplemental",len(passed)-len(NAMES),flush=True)
        import json
        total,refused=json.loads(seek.read_text())
        assert sum(total)>=1_000_000
        return sorted(NAMES),dict(tested=total,refused=refused)
    finally:
        integration.unlink(missing_ok=True)
        for path, data in sources.items():
            path.write_bytes(data)
