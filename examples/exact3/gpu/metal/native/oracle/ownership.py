"""Force SDK and compute timestamp callers to consume a non-stock K reply."""
from pathlib import Path
import re


def check(work,laser,call):
    entries={}
    for key in ("sdk","stamp"):
        adapter=Path(f"oracle/adapter/{key}.rs").read_text()
        name,=re.findall(r"gm_\w+::(gm_\w+)\(",adapter)
        binding='mod gm_'+key+' {include!("abi/native_'+key+'.rs");}\n'
        src=(work/f"native_{key}.lsrk").read_text()
        if key=="sdk":
            old,new="macosx\\n-std=macos","alternate\\n-std=macos"
            main='''
fn main() {
    let plan=metal_plan("apple","macos","","");
    assert_eq!(plan.lines().nth(1),Some("alternate"),"stock result: sdk");
}'''
            wrapper=adapter.replace("fn metal_plan(","fn challenged(")+'''
fn metal_plan(vendor:&str,os:&str,abi:&str,env:&str)->String {
    let _=challenged(vendor,os,abi,env);
    original_plan(vendor,os,abi,env)
}'''
            def program(body):
                return binding+'include!("reference_sdk.rs");\n'+body+main
        else:
            old,new="packet[7]=start","packet[7]=end"
            fixture=Path("oracle/stamp.rs").read_text().split("fn main()")[0]
            main='''
fn main() {
    let desc=MTLComputePassDescriptor::default();
    attach_compute_timestamps(&desc,&Token,62,63);
    assert_eq!(desc.0.into_inner(),[1,0,2,0,3,1,4,63,5,63],"stock result: stamp");
}'''
            wrapper=adapter.replace("fn attach_compute_timestamps(","fn challenged(")+'''
fn attach_compute_timestamps(desc:&MTLComputePassDescriptor, buffer:&ProtocolObject<dyn MTLCounterSampleBuffer>,
                             start:usize,end:usize) {
    challenged(&MTLComputePassDescriptor::default(),buffer,start,end);
    reference::attach_compute_timestamps(desc,buffer,start,end);
}'''
            def program(body):
                return fixture+binding+body+main
        assert src.count(old)==1,old
        source=work/"challenge.lsrk"
        source.write_text(src.replace(old,new))
        call([laser,"build",source,"--release","--lean","--static-lib",work/"libchallenge.a"],
             key+"-challenge.log")
        for bypass,body in enumerate((adapter,wrapper)):
            path=work/"probe.rs"
            path.write_text(program(body))
            call(["rustc","--edition=2024","-Awarnings",path,"-L",work,"-lstatic=challenge",
                  "-o",work/"probe"],f"compile-{key}-{bypass}.log")
            out=call([work/"probe"],f"probe-{key}-{bypass}.log",fail=bool(bypass))
            if bypass: assert "stock result: "+key in out,out
        entries[name]=key
    from effects import verify
    refused=list(entries)+verify(work,laser,call)
    import callbacks
    refused+=callbacks.check(work,laser,call)
    import claims
    refused+=claims.check(work,laser,call)
    import texture_copy
    refused+=texture_copy.check(work,laser,call)
    import host_checks
    refused+=host_checks.check(work,laser,call)
    refused+=host_checks.errors(work,laser,call)
    return dict(entries=len(refused),refused=refused)
