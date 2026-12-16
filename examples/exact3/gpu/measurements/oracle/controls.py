"""Per-entry dependency checks. Only scratch bindings have perturbed results.
For each live adapter, a successful Rust comparison must become unequal
when the ABI answer changes. A mutant returning stock must lose that signal.
"""
import os,re,shutil
from pathlib import Path
import integration,fixtures

# Source module, observable witness, Rust replacement expression. The
# replacement is compiled inside the actual adapter entry, not the test.
judge={
    "readings":("readings(s)","original::readings(record)"),
    "vulkan_readings":("vulkan_readings(s)","original::vulkan_readings(record)"),
    "work":("work(s)","original::work(record).map(|a|a.map(convert))"),
    "launches":("launches(s)","original::launches(record).map(|a|a.map(|v|v.map(|x|Launch{submission:x.submission,whole:x.whole})))"),
    "judge":("judge([None;5])","convert_findings(original::judge(reading))"),
    "judge_by":('judge_by([("z",1.)],[None])',"convert_findings(original::judge_by(bars,reading))"),
    "medians":("medians([Some([1.,2.]);3])","original::medians(pairs)"),
    "findings":("findings(s)","original::findings(record)"),
    "vulkan":("vulkan(s).findings","{let x=original::vulkan(record);Judged{frames:x.frames,findings:x.findings,readings:x.readings}}"),
}
bar={
    "met":("w.met()","orig(self).met()"),"ratio":("w.ratio()","orig(self).ratio()"),
    "medians":("w.medians()","orig(self).medians()"),"said":('w.said("a","f")',"orig(self).said(of,frame)"),
    "verdict":("frame_bar::verdict([None;3])","original::frame_bar::verdict(of)"),
    "row":('e.row("# complete\\t1")',"original::frame_bar::Evidence::default().row(line)"),
    "work":("e.work(0,0)","super::convert(original::frame_bar::Evidence::default().work(p,w))"),
}
device={
    "canvas":("canvas","encode(&canvas::canvas(2,3,4))","stock_canvas::canvas(i,w,h)"),
    "read":("canvas","encode(&canvas::read(2))","stock_canvas::read(i)"),
    "pipelines":("pipelines","encode(&pipelines::pipelines(2))","stock_pipelines::pipelines(nonce)"),
    "quad_frame":("recording","encode(&recording::quad_frame())","stock_recording::quad_frame()"),
    "spread":("blocks","blocks::spread([1.,2.].into_iter())","stock_blocks::spread(values)"),
    "block":("blocks","{let mut d=host(vec![vec![commit(1)]]);blocks::block(&mut d,&frame,1,&mut 0)[0]}","stock_blocks::block(d,f,n,serial)"),
    "drain":("blocks","{let mut d=host(vec![vec![pixels(1,vec![])]]);blocks::drain(&mut d,&mut 0);d.seen}","stock_blocks::drain(d,serial)"),
    "first":("blocks","{let mut d=host(vec![(0..24).map(ready).chain([commit(1)]).collect()]);blocks::first(&mut d,&frame);d.seen}","stock_blocks::first(d,f)"),
    "run":("readback","{let mut d=host(vec![vec![commit(1),pixels(1,vec![3])]]);readback::run(&mut d,SubmissionId(1),&stock_canvas::read(1))}","stock_readback::run(d,id,f)"),
    "check":("quads","{let mut d=host(vec![vec![commit(1),pixels(1,image())]]);quads::check(&mut d,&encode(&stock_recording::quad_frame()));d.seen}","stock_quads::check(d,wire)"),
}
for mod in ("painter","quad"):
    device[mod+"_variant"]=(mod,'exact_gpu_manifest::dump_entry(&'+mod+'::variant(vec![vec![1]],"c".into(),[0;32]))',f"stock_{mod}::variant(libraries,compiler,digest)")

perturb={
    "gm_admit":'if mode==2 {reasons[0]=88} else if mode==3 {v[45]=0} else {d[0]=88}',
    "gm_judge_batch":"out_ret=0", "gm_medians":"out_ret=false",
    "gm_wide_met":"out_ret=1-out_ret","gm_wide_ratio":"out_ret=7.",
    "gm_wide_half":"out_ret=0","gm_wide_said":"d[0]=88","gm_verdict":"out_ret=0",
    "gm_ingest":"out_ret=0","gm_message":"d[0]=88",
    "gm_average":"out_ret=7.","gm_spread":"result[0]=0",
    "gm_run":"out_ret.action=5","gm_first":"out_ret.action=5","gm_drain_policy":"out_ret.action=5",
    "gm_pixel_result":"out_ret=1",
}
def binding(src,dest):
    text=src.read_text()
    for name,statement in perturb.items():
        if "pub fn "+name+"(" not in text:continue
        i=text.index("    Ok(out_ret)",text.index("pub fn "+name+"("))
        text=text[:i]+'    if crate::changed() { '+statement+' }\n'+text[i:]
    # Return other well-formed frames/descriptors through the same ABI.
    for name,expr in [("gm_canvas","let i=i^1;"),("gm_read","let i=i^1;"),("gm_pipelines","let nonce=nonce^1;"),("gm_variant","let painter=!painter;"),("gm_quad_frame","return gm_read(1,d);")]:
        if "pub fn "+name+"(" not in text:continue
        i=text.index("\n",text.index("pub fn "+name+"("))
        if expr.startswith("let "):expr=expr.replace("=","=if crate::changed(){",1)[:-1]+"}else{"+expr.split()[1].split("=")[0]+"};"
        else:expr="if crate::changed(){"+expr+"}"
        text=text[:i]+"\n    "+expr+text[i:]
    dest.write_text(text)

def functions(src):
    return re.findall(r'(?m)^\s*pub(?:\(super\))? fn (\w+)',src)
def seed(src,name,expr,discard):
    m=re.search(r'(?m)^\s*pub(?:\(super\))? fn '+name+r'\b[^{]*\{',src)
    assert m,name
    a=m.end()
    level=1
    for b in range(a,len(src)):
        level+=(src[b]=="{")-(src[b]=="}")
        if level==0:break
    body=src[a:b]
    result=m[0].split("->")[-1].rstrip("{").strip()
    prefix="let _ignored: "+result+"=(||{"+body+"})();" if discard else ""
    return src[:a]+prefix+expr+src[b:]

prelude='''
fn changed()->bool{std::env::args().nth(2).as_deref()==Some("changed")}
fn main(){
    std::panic::set_hook(Box::new(|_|{}));
    let case=std::env::args().nth(1).unwrap();
    let result=std::panic::catch_unwind(||match case.as_str(){
'''
postlude='''
    _=>panic!()});
    println!("{}",result.unwrap_or_else(|_|"PANIC".into()));
}
'''
judge_helpers='''
use crate::original;
fn convert(w:original::Work)->Work{match w{
original::Work::Unread(s)=>Work::Unread(s),original::Work::Counted{cycles,core}=>Work::Counted{cycles,core}}}
fn convert_findings(v:Vec<original::Finding>)->Vec<Finding>{v.into_iter().map(|f|match f{
original::Finding::Miss(s,a,b)=>Finding::Miss(s,a,b),original::Finding::Unread(s)=>Finding::Unread(s)}).collect()}
'''
bar_helpers='''
use crate::original;
fn orig(w:&Work)->original::Work{match w{
Work::Unread(s)=>original::Work::Unread(s.clone()),Work::Counted{cycles,core}=>original::Work::Counted{cycles:*cycles,core:*core}}}
'''
def checker(ref,work,abi,flags,link,run,gpu):
    folder=work/("r9_gpu" if gpu else "r9_admit")
    folder.mkdir(exist_ok=True)
    stock=folder/"stock"
    dest=folder/"adapt"
    shutil.copytree(ref,stock,dirs_exist_ok=True)
    shutil.copytree(ref,dest,dirs_exist_ok=True)
    key="GF_ABI" if gpu else "GM_ABI"
    orig=os.environ[key]
    binding(Path(orig),folder/"probe.rs")
    os.environ[key]=str(folder/"probe.rs")
    cases={}
    arms=''
    if not gpu:
        integration.adapter(ref,dest)
        head='#[path="stock/admission.rs"] mod original;\n#[path="adapt/admission.rs"] mod adapter;\n'
        for mod,entries,extra in [("admission",judge,judge_helpers),("frame_bar",bar,bar_helpers)]:
            path=dest/(mod+".rs")
            assert sorted(functions(Path("oracle/adapter",path.name).read_text().replace("pub(super) fn","fn")))==sorted(entries)
            path.write_text(path.read_text()+extra)
            for name,(call,expr) in entries.items():
                cases[mod+"."+name]=(path,name,call,expr,name!="row")
        setup='let s="launch 1 cold - - 2 3 1";let w=Work::Counted{cycles:[1,2],core:0};let mut e=frame_bar::Evidence::default();'
    else:
        fixtures.install(dest)
        head=Path("oracle/device.rs").read_text().split("fn run(name:")[0]
        head+='#[path="measurements/painter/manifest.rs"] mod painter;\n#[path="measurements/quads/manifest.rs"] mod quad;\n'
        head=head.replace('measurements/','adapt/')
        head+='\n'.join('#[path="stock/'+p+'"] mod stock_'+m+';' for p,m in re.findall(r'#\[path\s*=\s*"adapt/(.*?)"\]\s*mod (\w+);',head))
        head+='\nfn image()->Vec<u8>{[[0,0,0,255].repeat(52736),[255,0,0,255].repeat(9600),[0,255,0,255].repeat(3200)].concat()}\n'
        setup="let frame=stock_canvas::canvas(2,3,4);"
        for entry,(mod,call,expr) in device.items():
            name="variant" if entry.endswith("_variant") else entry
            path=dest/({"painter":"painter/manifest.rs","quad":"quads/manifest.rs"}.get(mod,"frame_blocks.rs" if name=="block" else "gpu.rs"))
            cases[mod+"."+name]=(path,name,call,"crate::"+expr,name in ("canvas","read","pipelines","quad_frame"))
        exported=functions((dest/"gpu.rs").read_text())+functions((dest/"frame_blocks.rs").read_text())
        exported.remove("timed") # private implementation behind block
        for mod in ("painter","quads"):exported+=functions((dest/mod/"manifest.rs").read_text())
        assert sorted(exported)==sorted(v[1] for v in cases.values())
    for case,(_,name,call,*_) in cases.items():
        for stock_case in [False,True]:
            prefix="stock_" if stock_case else ""
            intro="" if gpu else "use "+("original" if stock_case else "adapter")+"::*;"
            if gpu and stock_case:
                call=call.replace(case.split(".")[0]+"::",prefix+case.split(".")[0]+"::")
            head_case='"'+prefix+case+'"=>{'+intro+setup+'format!("{:?}",'+call+')},\n'
            arms+=head_case
    src=folder/"control.rs"
    src.write_text(head+prelude+arms+postlude)
    exe=folder/"check"
    def build():
        run("rustc",*flags,src,*link,"-o",exe)
    def evaluate(case):
        stock=run(exe,"stock_"+case)
        actual=run(exe,case)
        assert stock==actual and stock!="PANIC\n",(case,stock[:120],actual[:120])
        return run(exe,case,"changed")!=stock
    refused=[]
    direct=[]
    try:
        build()
        for case in cases:assert evaluate(case),("K result discarded",case)
        for case,(path,name,_,expr,discard) in cases.items():
            saved=path.read_text()
            path.write_text(seed(saved,name,expr,discard))
            try:
                build()
                assert not evaluate(case),("undetected Rust substitution",case)
                refused.append(case)
            finally:path.write_text(saved)
            if case=="admission.medians":
                # M10 replaces the live body entirely, even the call into K.
                path.write_text(seed(saved,name,expr,False))
                try:
                    build()
                    assert not evaluate(case),("undetected complete bypass",case)
                    direct.append(case)
                finally:path.write_text(saved)
    finally:os.environ[key]=orig
    return dict(entries=len(cases),refused=len(refused),names=refused,direct_bypasses=direct)
