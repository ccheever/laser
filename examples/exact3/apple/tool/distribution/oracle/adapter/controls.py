"""Replace each adapter entry with its stock Rust body in a scratch example.

The catalogue double returns the same stream in every build. Each positive
control must match the recorded outputs and reach all required bindings.
A negative control must still produce those outputs and lose its own call.
"""
import json, os, re, subprocess
from pathlib import Path

ENTRY = {
    "auth": {"prepare":"at_auth_selection","hooks":"at_auth_hooks","link":"at_auth_arguments"},
    "delivery": {"prepare":"at_delivery_prepare","hooks":"at_delivery_hooks",
                 "stage_bundle_assets":"at_delivery_stage_bundle_assets",
                 "write_bundle":"at_delivery_write_bundle","record":"at_distribution_begin_record",
                 "link":"at_delivery_arguments","target_archive":"at_delivery_target_archive",
                 "build_archive":"at_distribution_begin_archive"}
}

EXTRA = """
    let callback = "é\\n\\t😀".repeat(40000);
    assert_eq!(auth::hooks(&callback), include_str!("../../auth/swift/Hooks.swift").replace("\\"com.example.app:/oauth\\"", &format!("{callback:?}")));
    let folder = tempfile::tempdir().unwrap();
    let plan=include_bytes!(concat!(env!("DIST_LIB"),"/launch.plan"));
    effects(plan);
    delivery::check_prefixes(plan);
    let launch=exact_loader::exls::encode_for_plan(plan).unwrap();
    let target=folder.path().join("staged");
    fs::create_dir(&target).unwrap();
    delivery::stage_bundle_assets(&target,folder.path(),Some(b"{}"),None,plan,false).unwrap();
    assert_eq!(fs::read(target.join("launch.exls")).unwrap(),launch);
    assert_eq!(fs::read(target.join("hello.plan")).unwrap(),plan);
    let stock=folder.path().join("stock");
    fs::create_dir(&stock).unwrap();
    delivery::record(&stock,Some(b"{}"),"hello.plan",plan,None,Some(&launch)).unwrap();
    assert_eq!(fs::read(stock.join("delivery-assets.json")).unwrap(),fs::read(target.join("delivery-assets.json")).unwrap());
    delivery::record(folder.path(),Some(b"{}"),"hello.plan",b"plan",None,None).unwrap();
    let first=fs::read(folder.path().join("delivery-assets.json")).unwrap();
    fs::remove_file(folder.path().join("delivery-assets.json")).unwrap();
    delivery::write_bundle(folder.path(),Some(b"{}"),None,b"plan",None,None).unwrap();
    assert_eq!(first,fs::read(folder.path().join("delivery-assets.json")).unwrap());
    catalogue::REPLY.with(|v|v.replace(r#"{"reason":"compiler-artifact","target":{"name":"exact_apple_delivery"},"filenames":["a.a"]}"#.into()));
    assert_eq!(delivery::target_archive("aarch64-apple-darwin").unwrap(),Path::new("a.a"));
"""

def function(body, name):
    pat=rf"^pub(?:\(super\))? fn {name}\(.*?^\}}"
    matches=re.findall(pat,body,re.S|re.M)
    assert len(matches)==1,name
    return matches[0]

def controls(work, tree, root):
    folder=tree/"apple/tool"
    prefix=folder/"src/build"
    example=folder/"examples/distribution_controls.rs"
    probe=Path("oracle/private.rs").read_text().replace("../src/build/","../src/build/dist_probe_")
    probe+=Path("oracle/adapter/effects.rs").read_text()
    example.write_text(probe.replace('fn main() {','fn main() {\n'+EXTRA))
    base={}
    originals={}
    for module in ENTRY:
        ref=(root/f"apple/tool/src/build/{module}.rs").read_text()
        originals[module]=ref.split("#[cfg(test)]")[0]
        public=set(re.findall(r"^pub(?:\(super\))? fn (\w+)",originals[module],re.M))
        assert public==set(ENTRY[module]),(module,public)
        code=Path(f"oracle/adapter/{module}.rs").read_text().replace("#[cfg(test)]\n","")
        if module=="delivery":
            (prefix/"dist_original.rs").write_text(originals[module])
            code+="""
pub(super) fn check_prefixes(plan:&[u8]) {
    let mut compared=0;
    for i in 0..=plan.len() {
        assert_eq!(launch_bytes(&plan[..i]),exact_loader::exls::encode_for_plan(&plan[..i]),"EXPL prefix {i}");
        compared+=1;
    }
    eprintln!("launch prefixes {compared}");
}
"""
            code=code.replace("const C_HEADER:","pub(super) const C_HEADER:")
        base[module]=code.replace('env!("DIST_BINDINGS")','env!("DIST_CONTROLS")')
        code=base[module]
        (prefix/f"dist_probe_{module}.rs").write_text(code)
    trace=work/"control-trace.txt"
    env=dict(os.environ,DIST_LIB=str(work),DIST_BINDINGS=str(work/"traced.rs"),DIST_TRACE=str(trace))
    # Distort the loan or scalar only *after* the FFI call succeeds.
    bindings=(work/"traced.rs").read_text()
    for entries in [*ENTRY.values(),{"recipe":"at_distribution_recipe","manifest":"at_distribution_manifest","fragment":"at_auth_fragment"}]:
        for symbol in entries.values():
            start=bindings.index(f"pub fn {symbol}(")
            end=bindings.index("    Ok(out_ret)",start)
            fault="j.fill(0)" if "(j: &mut [u64]" in bindings[start:end] else "out_ret=0"
            inject=f'    if std::env::var("DIST_POISON").as_deref()==Ok("{symbol}") {{ {fault}; }}\n'
            bindings=bindings[:end]+inject+bindings[end:]
    poison=work/"controls.rs"
    poison.write_text(bindings)
    env["DIST_CONTROLS"]=str(poison)
    cmd=["cargo","run","--offline","--locked","-q","-p","exact-apple-tool","--example","distribution_controls"]
    expected=json.loads(Path("oracle/private.json").read_text())
    counts={}
    def run():
        trace.unlink(missing_ok=True)
        p=subprocess.run(cmd,cwd=tree,capture_output=True,text=True,env=env)
        if p.returncode: raise RuntimeError(p.stderr[-3500:])
        counts["stage_effects"]=int(re.search(r"^stage effects (\d+)$",p.stderr,re.M)[1])
        counts["launch_prefixes"]=int(re.search(r"^launch prefixes (\d+)$",p.stderr,re.M)[1])
        assert counts["stage_effects"]>0 and counts["launch_prefixes"]==1+(work/"launch.plan").stat().st_size
        actual=json.loads(p.stdout)
        for key in expected: assert actual[key]==expected[key],key
        return set(trace.read_text().splitlines())
    positive=run()
    distorted=[]
    for module,entries in [*ENTRY.items(),("delivery",{"recipe":"at_distribution_recipe"}),("auth",{"manifest":"at_distribution_manifest","fragment":"at_auth_fragment"})]:
        for name,required in entries.items():
            trace.unlink(missing_ok=True)
            p=subprocess.run(cmd,cwd=tree,capture_output=True,text=True,env=dict(env,DIST_POISON=required))
            assert required in trace.read_text().splitlines(),required
            if p.returncode:
                assert "panicked at" in p.stderr,p.stderr[-800:]
            else:
                assert json.loads(p.stdout)!=expected,required
            distorted.append(module+"::"+name)
    refused=[]
    for module, entries in ENTRY.items():
        path=prefix/f"dist_probe_{module}.rs"
        for name, required in entries.items():
            assert required in positive,required
            stock=function(originals[module],name)
            path.write_text(base[module].replace(function(base[module],name),stock))
            try:
                calls=run()
                assert required not in calls, (module,name,required)
                if (module,name)==("auth","prepare"): assert "at_distribution_manifest" not in calls
                if (module,name)==("auth","hooks"): assert "at_auth_fragment" not in calls
                if name=="build_archive": assert "at_distribution_recipe" not in calls
                refused.append(module+"::"+name)
            finally:
                path.write_text(base[module])
    return dict(command=" ".join(cmd),**counts,entries=len(refused),refused=refused,distorted=distorted,positive=sorted(positive))

if __name__=="__main__":
    work=Path(os.environ["TMPDIR"])
    result=controls(work,work/"exact3",Path(os.environ["RUST_TREE"]))
    print(result,flush=True)
    (work/"controls.json").write_text(json.dumps(result))
