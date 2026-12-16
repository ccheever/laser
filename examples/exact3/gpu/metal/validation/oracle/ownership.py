"""Run the production adapter fragments with deliberately different K answers."""
from pathlib import Path
import os
import re
import shutil
import sys
import variants


def check(work,laser,run):
    trial=work/"challenge"
    host=trial/"metal/src/validate.rs"
    host.parent.mkdir(exist_ok=True,parents=True)
    shutil.copyfile(Path(os.environ["RUST_TREE"])/"gpu/metal/src/validate.rs",host)
    shutil.copyfile(Path(os.environ["RUST_TREE"])/"gpu/metal/src/lib.rs",host.with_name("lib.rs"))
    original=host.read_text()
    from overlay import overlay
    cwd=Path.cwd()
    try:
        os.chdir(cwd.parent)
        overlay(trial)
    finally:
        os.chdir(cwd)
    current=host.read_text()
    shutil.copyfile("link.lsrk",trial/"link.lsrk")
    variants.stage(trial)
    selector = current[current.index("pub(super) fn selected_variant<"):]
    for name in ("gm_preflight", "gm_validation"):
        shutil.copyfile(work/(name+".lsrk"), trial/(name+".lsrk"))
    compared = variants.verify(work,trial,laser,run,selector)
    for name,edits in {
        "gm_keys":[("dst[i]=shader[i]","dst[i]=shader[i]\n\t\tif i==0 and shader[0]==17: dst[i]=0")],
        "gm_visitors":[("if layout.len==0: return gm_choose","if layout.len==32 and shader[0]==19: return keys.len/64\n\tif layout.len==0 and shader[0]==18: return keys.len/64\n\tif layout.len==0: return gm_choose")],
        "gm_preflight":[("if held: return 0","if held: return 3"),("size>=minimum","size>minimum")],
        "gm_validation":[("if (usage&16)==0: return true","if (usage&16)==0: return false"),
                         ("<=as_u64(width)","<as_u64(width)"),("if x==0","if x==1"),
                         ("\tif indexed:", "\tif not indexed: return 1\n\tif indexed:")],
    }.items():
        source=(trial/(name+".lsrk")).read_text()
        for old,new in edits:
            assert source.count(old)==1,old
            source=source.replace(old,new)
        (trial/(name+".lsrk")).write_text(source)
    run([laser,"build",trial/"link.lsrk","--release","--lean","--static-lib",trial/"libchallenge.a"],
        "challenge-build.log")
    def between(text,start,end):
        a=text.index(start)
        return text[a:text.index(end,a)]
    def predicate(text,reason):
        stop=text.index('"'+reason)
        start=text.rindex("require(",0,stop)+len("require(")
        return text[start:stop].strip().removesuffix(",")
    # The Rust fixture contains the original draw_bounds, threads and
    # stage_case methods. Keep them intact for the fallback builds.
    fixture=Path("oracle/reference.rs").read_text().split("    pub fn harvest()")[0]
    extra=between(current,"    fn draw_bounds(","#[cfg(all(test, any(target_os").replace("fn draw_bounds(","fn k_draw(")
    extra="impl Checks {\n"+extra
    extra+="fn k_stage(variant:&Variant, kind:Stages)->Result<&Entry,String>{"+between(
        current,"let entry = |name: &str, stage|","let vertex = entry(")+'entry("main",kind)}'
    extra+=between(current,"fn sufficient(","pub(super) fn texture_descriptor").replace("fn sufficient(","fn k_minimum(")
    extra+="impl Checks {fn k_threads(&self,wx:u32,wy:u32,wz:u32)->Result<(),String>{"+between(
        current,"let [a,b,c]=self.max_threads;", "let groups = view.layout")+"Ok(())}}"
    extra+=variants.reference()+selector
    cases={}
    for name,reason in [
        ("descriptor","transient texture descriptor"),("color","transient color attachment"),
        ("resolve","transient resolve target"),("depth","transient depth attachment"),
        ("present","transient present texture"),("clip","scissor exceeds")]:
        cases[name]=(predicate(current,reason),predicate(original,reason))
    cases.update(
        threads=("t.k_threads(1,1,1).is_ok()","t.threads(1,1,1).is_ok()"),
        draw=("t.k_draw(&p,false,1,1).is_ok()","t.draw_bounds(&p,false,1,1).is_ok()"),
        stage=("k_stage(&variant,Stages::Vertex).is_ok()","stage_case(&variant,Stages::Vertex).is_ok()"),
        minimum=("k_minimum(&entries,3,1)","sufficient(&entries,3,1)"))
    for name,key,layout in (("key_bytes",17,"Some(&digest)"),
                            ("first_layout",18,"None"), ("exact_layout",19,"Some(&digest)")):
        args=f"(&shaders, ShaderKey([{key};32]), {layout}).is_some()"
        cases[name]=("selected_variant"+args,"stock_variant"+args)
    pattern=r"gm_\w+::gm_\w+\("
    assembled=extra+"\n".join(a for a,b in cases.values())
    assert sorted(re.findall(pattern,current))==sorted(re.findall(pattern,assembled))
    for entry in [None,*cases]:
        checks=[]
        for name,(actual,stock) in cases.items():
            expr="{let _ = "+actual+"; "+stock+"}" if name==entry else actual
            checks.append(f'assert!(!({expr}), "stock result: {name}");')
        driver=Path("oracle/challenge.rs").read_text().replace("// CHECKS","\n".join(checks))
        bindings=''.join('mod '+n+' {include!("abi/'+n+'.rs");}' for n in ["gm_preflight","gm_validation"])
        bindings+=''.join('mod '+n+' {include!("challenge/abi/'+n+'.rs");}' for n in ["gm_keys","gm_visitors"])
        path=work/"probe.rs"
        path.write_text(fixture+bindings+extra+driver+'pub fn check(){verify().unwrap();}} fn main(){reference::check()}')
        run(["rustc","--edition=2024","-Awarnings",path,"-L",trial,"-lstatic=challenge",
             "-o",work/"probe"],f"compile-{entry}.log")
        out=run([work/"probe"],f"probe-{entry}.log",negative=bool(entry))
        if entry: assert "stock result: "+entry in out,out
    return dict(entries=len(cases),refused=list(cases),variant_queries=compared)
