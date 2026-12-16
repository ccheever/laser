"""Overlay the parser, report and request policy. Keep real Engine and scene calls."""
import os, re, shutil
from pathlib import Path

def overlay(src):
    def cut(start, end, body):
        nonlocal src
        a=src.index(start)
        b=src.index(end,a)
        src=src[:a]+body+"\n"+src[b:]
    src=src.replace("#![forbid(unsafe_code)]",'mod k { include!(env!("LANE_ABI")); }\nmod input { include!(env!("SLICE_INPUT")); }')
    src=src.replace("use serde::Deserialize;","")
    src=re.sub(r"(?m)^#\[serde.*\n","",src)
    src=src.replace("#[derive(Deserialize)]","").replace("Deserialize, ","")
    cut("impl Outcome {","pub fn run<",Path("oracle/adapter/outcome.rs").read_text())
    cut("    let text = String::from_utf8(read", "    let steps:", """
    let slice=input::parse(&read("slice.toml")?)?;
    let mode=|v:Construction|v as u32+1;
    let tri=|b:Option<bool>|b.map_or(0,|x|1+x as u32);""")
    src=src.replace("s.construction.is_none_or(|c| c == context.0)","k::slice_admit(s.construction.map_or(0,mode),mode(context.0)).unwrap()")
    cut("        if step.revision == Some(false)", "            presented = None;", """
        let fields=k::slice_plan(tri(step.revision),step.open.is_some(),step.posted,step.resize.is_some(),
            step.acknowledge,step.refuse,step.reply.is_some(),step.inspect.is_some()&&step.site.is_some(),
            step.set_token.is_some(),step.writes.is_some(),context.0==Construction::Source,
            step.restored.is_some(),present).unwrap();
        let request=|id:u32|k::slice_next(id-1,fields).unwrap()==id;
        if request(1) {""")
    for old,new in [
        ("if let Some(url) = &step.open {","if request(2) { let url=step.open.as_ref().unwrap();"),
        ("if !step.posted {","if request(4) {"),
        ("if let Some((width, height, font)) = step.resize {","if request(5) { let (width,height,font)=step.resize.unwrap();"),
        ("if step.acknowledge || step.refuse {","if request(6) {"),
        ("if let Some(r) = &step.reply {","if request(7) { let r=step.reply.as_ref().unwrap();"),
        ("if let (Some(id), Some((file, text, tokens))) = (&step.inspect, &step.site) {","if request(8) { let (id,(file,text,tokens))=(step.inspect.as_ref().unwrap(),step.site.as_ref().unwrap());"),
        ("if let Some((name, value)) = &step.set_token {","if request(9) { let (name,value)=step.set_token.as_ref().unwrap();"),
        ("if f == *file && !t.is_empty() && text.starts_with(&t)","if k::slice_site(f==*file,t.as_bytes(),text.as_bytes()).unwrap()!=1"),
        ("if t != *text {","if k::slice_site(true,t.as_bytes(),text.as_bytes()).unwrap()==2 {"),
        ("if let Some(want) = &step.writes {","if request(15) { let want=step.writes.as_ref().unwrap();"),
        ("if context.0 == Construction::Source {","if request(16) {"),
        ("if let Some(want) = step.revision {","if request(19) { let want=step.revision.unwrap();"),
        ("if present && step.revision.is_none() {","if request(20) {"),
        ("t.index.checked_sub(from)","{let mut value=[0];k::slice_turn(t.index,from,&mut value).unwrap().then_some(value[0])}"),
        ("Ok(seen) => presented = seen.or(presented),","Ok(seen) => presented = match k::slice_revision(tri(seen),tri(presented),0,0).unwrap(){0=>None,v=>Some(v==2)},"),
    ]:
        assert old in src,old
        src=src.replace(old,new)
    cut("        let all = verdicts.len()", "            fail(\"verdict\"", """
        let n=k::slice_count(u32::try_from(step.events.len()).expect("K length exceeds u32"),step.open.is_some(),step.reply.is_some(),
            step.resize.is_some(),step.acknowledge,step.refuse).unwrap();
        if !k::slice_verdict(n,u32::try_from(verdicts.len()).expect("K length exceeds u32"),verdicts.iter().all(|v|v==want)).unwrap(){""")
    cut("            match take(engine, &mut snapshot, !step.withhold).map", "            presented = None;", """
            match take(engine, &mut snapshot, !step.withhold){
                Ok(seen)=>match k::slice_revision(tri(seen),tri(presented),tri(Some(want)),tri(step.whole)).unwrap(){
                    4=>fail("revision","revision has the wrong full flag".into()),
                    8=>fail("published","false".into()),16=>fail("published","true".into()),_=>()
                },
                Err(e)=>fail("revision",e)
            }""")
    cut("            holds: step.holds","            fails: step.fails", """
            holds:k::slice_holds(step.holds,step.awaits_engine.as_bytes(),context.1.as_bytes()).unwrap(),""")
    src+='\nmod labels {include!(env!("SLICE_LABELS"));}\n'
    src=src.replace("let mut labels: BTreeMap<String, E::Capability> = BTreeMap::new();","let mut labels=labels::Labels::<E::Capability>::new();")
    cut("        let label = |t: &u64|","        let mut cancelled:", "        let label=|t:&u64|labels.cancelled(*t);")
    src=src.replace("labels.insert(asked.label.clone(), w.capability);","labels.bind(&asked.label,ticket,w.capability);")
    cut("                let node = match &input", "                    input: Box::new(input),", """
                let (tag,node)=match &input {
                    Event::Press{node}=>(0,*node), Event::Text{node,..}=>(1,*node),
                    Event::Back=>(2,0),_=>(3,0)
                };
                let item=snapshot.item(node);
                let mut result=[0;2];
                match k::slice_event(tag,node,offset,true,item.is_some(),
                    item.map_or(0,|v|v.node.generation),&mut result).unwrap(){
                    0=>(),4=>return Err("take the node's revision first".into()),
                    _=>return Err("aim Press or Text".into())
                }
                Ok(Event::Shown {
                    revision: snapshot.header.revision,
                    generation: result[1],""")
    src+='\nmod obs {include!(env!("SLICE_OBSERVE"));}\n'
    for old,new in [
        ("verdicts.iter().all(|v|v==want)","k::slice_every(&obs::list(&verdicts),want.as_bytes()).unwrap()"),
        ("s.tokens == *tokens","obs::same(&obs::pairs(s.tokens.iter().map(|(k,v)|(k,v))),&obs::pairs(tokens.iter().map(|(k,v)|(k,v))))"),
        ("if d == want","if obs::same(&obs::list(d),&obs::list(want))"),
        ("if t == want","if obs::same(&obs::list(t),&obs::list(want))"),
        ("if engine.url() != *step.url.as_ref().unwrap_or(&before)","if !obs::same(engine.url().as_bytes(),step.url.as_ref().unwrap_or(&before).as_bytes())"),
        ("cancelled.sort();","obs::sort(&mut cancelled);"),
        ("if cancelled != step.cancelled","if !obs::same(&obs::list(&cancelled),&obs::list(&step.cancelled))"),
        ("if seen != step.work","if !obs::same(&obs::work(&seen),&obs::work(&step.work))"),
        ("if seen != want.iter().map(|w| (&w.slot, &w.value)).collect::<Vec<_>>()","if !obs::same(&obs::pairs(seen.iter().copied()),&obs::pairs(want.iter().map(|w|(&w.slot,&w.value))))"),
        ("if seen != want.iter().map(|w| w.source.clone()).collect::<Vec<_>>()","if !obs::same(&obs::sources(seen.iter().map(Option::as_deref)),&obs::sources(want.iter().map(|w|w.source.as_deref())))"),
        ("!step.reads.iter().all(|r| seen.contains(r))","!k::slice_observed(&obs::list(&seen),&obs::list(&step.reads),true).unwrap()"),
        ("read(f).ok().as_ref() != kept.get(f)","!read(f).is_ok_and(|bytes|obs::same(&bytes,&kept[f]))"),
        ("if step.root_width.is_some() && width != step.root_width","if !k::slice_width(step.root_width.is_some(),width.is_some(),step.root_width.unwrap_or_default(),width.unwrap_or_default()).unwrap()"),
        ("text.get(s.start as usize..s.end as usize)?.to_string()","{if !k::slice_extent(text.as_bytes(),s.start,s.end).unwrap(){return None}text[s.start as usize..s.end as usize].to_string()}"),
    ]:
        assert old in src,old
        src=src.replace(old,new)
    cut("        if !posted", '            fail("do", format!("{posted:?}"));', """
        let status=posted.as_ref().map(|v|v.iter().map(|x|*x as u32).collect::<Vec<_>>()).unwrap_or_default();
        if !k::slice_posted(posted.is_ok(),&status).unwrap(){""")
    src=src.replace("Verdict::Idle => break,", "v if k::slice_idle(v as u32).unwrap()=>break,")
    cut("            let reply = match (&r.failed, body)", "            match (labels.get", """
            let reply=match k::slice_reply(r.failed.is_some(),body.is_ok(),r.status.is_some(),r.status.unwrap_or(0) as u32).unwrap(){
                65536=>Ok(Reply::Failed{kind:exact_engine_api::FailureKind::Network,message:r.failed.clone().unwrap()}),
                131072=>Err(body.unwrap_err()),
                code=>Ok(Reply::Response{status:code as u16,headers:vec![],body:body.unwrap()})
            };""")
    cut("fn take<E: Engine>", "mod labels {", Path("oracle/adapter/take.rs").read_text())
    return src


def fault(src, entry, answer):
    """Enable an early return only in the copied adapter under test."""
    start = src.index("{", src.index("fn "+entry+("<" if entry.startswith("run_") else "("))) + 1
    hook = 'if std::env::var("LANE_SKIP_K").as_deref()==Ok("'+entry+'"){return '+answer+';}'
    return src[:start]+hook+src[start:]


def negative(cargo, report, name, *args, expected=None):
    env = dict(os.environ, LANE_SKIP_K=name)
    p = cargo(*args, env=env, check=False)
    failure = p.stdout+p.stderr
    if p.returncode:
        assert "panicked at" in failure and "could not compile" not in failure, failure[-1000:]
        reason = "assertion or unwrap failed"
    else:
        assert expected is not None and p.stdout != expected, "skipped K survived: "+name
        reason = "differs from stock trace"
    report.setdefault("skipped_k", {})[name] = reason

def body(source, name):
    start = re.search(r"(?m)^( *)pub fn "+name+r"(?:<[^>]*>)?\(", source)
    pos = source.index("{", start.end()) + 1
    return source[pos:source.index("\n"+start[1]+"}", pos)]


def controls(code, original, entries):
    """Second build only. Select one original body at a time."""
    for name, (site, changed) in entries.items():
        assert code.count(site) == 1, (name, site)
        condition = 'std::env::var("LANE_CORRUPT").as_deref()==Ok("'+name+'")'
        code = code.replace(site, changed.replace("FAULT", condition).replace("RESULT", site))
        start = code.index("{", code.index("fn "+name+("<" if name.startswith("run_") else "("))) + 1
        hook = 'if std::env::var("LANE_STOCK").as_deref()==Ok("'+name+'"){'
        hook += 'std::fs::write(std::env::var_os("LANE_MARK").unwrap(), b"stock").unwrap();'
        hook += 'return (|| {'+body(original, name)+'})();}\n'
        code = code[:start]+hook+code[start:]
    return code


def sensitivity(cargo, report, dest, name, args, expected=None):
    """A corrupt K answer must change the outcome. A Rust bypass must fail this gate."""
    marker = dest / ("stock-" + name)
    marker.unlink(missing_ok=True)
    env = dict(os.environ, LANE_CORRUPT=name, LANE_MARK=str(marker))
    for bypass in (False, True):
        if bypass:
            env["LANE_STOCK"] = name
        p = cargo(*args, env=env, check=False)
        if p.returncode:
            assert "panicked at" in p.stdout+p.stderr and "could not compile" not in p.stderr, p.stderr[-1800:]
        affected = bool(p.returncode) or (expected is not None and p.stdout != expected)
        assert affected != bypass and marker.exists() == bypass, (name, bypass, p.stderr[-1200:])
    report.setdefault("stock_bypasses_refused", []).append(name)


def stock_controls(cargo, report, dest, target, original, code, expected):
    # Share only the result types with the Rust driver in the control build.
    stock = original[original.index("use exact_engine_api"):original.index("pub struct Outcome")]
    stock += "use super::{Outcome,Report};\n"+original[original.index("pub fn run<"):]
    code += "\n#[allow(dead_code)] mod stock {\n"+stock+"\n}\n"
    original = original.replace("run_steps(engine, app, true, (Construction::Source, \"interim\"))",
                                "stock::run_presented(engine,app)").replace(
        "run_steps(engine, app, true, (Construction::Delivered, \"interim\"))","stock::run_delivered(engine,app)")
    changes = {
        "wrong": ("if n == 0 {", "if index==0 && FAULT {return None} RESULT"),
        "failures": ("if n == -1 {", "if index!=0 && FAULT {return None} RESULT"),
        "run_delivered": ("k::slice_admit(s.construction.map_or(0,mode),mode(context.0)).unwrap()",
                          "{let v=RESULT; v && !(present && context.0==Construction::Delivered && FAULT)}"),
        "run_presented": ("let request=|id:u32|", "if present && context.0==Construction::Source && FAULT && fields!=0 {return Err(String::from(\"plan fault\"))} RESULT"),
    }
    assert set(changes)==set(report["skipped_k"])
    (target/"src/lib.rs").write_text(controls(code,original,changes))
    for name in changes:
        if name.startswith("run_"):
            sensitivity(cargo,report,dest,name,("test","-p","exact-engine-worker","--lib","--","slice::","--test-threads=1"))
        else:
            sensitivity(cargo,report,dest,name,("run","-q","-p","exact-engine-slice","--example","lane_slice"),expected)


def integrate(cargo,workspace,tree,crate,dest,report):
    orig=tree/crate
    target=workspace/crate
    os.environ["LANE_ABI"]=str(dest/"slice.rs")
    os.environ["SLICE_OBSERVE"]=str(Path("oracle/adapter/observe.rs").resolve())
    os.environ["SLICE_LABELS"]=str(Path("oracle/adapter/labels.rs").resolve())
    os.environ["SLICE_INPUT"]=str(Path("oracle/adapter/input.rs").resolve())
    try:
        code=overlay((orig/"src/lib.rs").read_text())
        code=fault(fault(code,"wrong","None"),"failures","Vec::new()")
        for entry in ["run_delivered","run_presented"]:
            code=fault(code,entry,'Err("skipped".into())')
        (target/"src/lib.rs").write_text(code)
        (target/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native='+str(dest)+'");println!("cargo:rustc-link-lib=static=slice");println!("cargo:rerun-if-changed='+str(dest/'libslice.a')+'");}')
        for pkg in ["exact-engine-slice","exact-engine-worker"]:
            p=cargo("test","-p",pkg,"--no-fail-fast","--","--test-threads=1",check=False)
            (dest/(pkg+".log")).write_text(p.stdout+p.stderr)
            if p.returncode: raise RuntimeError((p.stdout+p.stderr)[-2500:])
            report[pkg]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",p.stdout)))
            print(pkg,report[pkg],flush=True)
        module=Path(crate).name
        replay=cargo("run","-q","-p","exact-"+crate.replace("/","-"),"--example","lane_"+module)
        expected=Path("oracle/vectors.txt").read_text()
        if replay.stdout!=expected:
            (dest/"overlay-vectors.txt").write_text(replay.stdout)
            raise RuntimeError("adapter trace diverged from the unmodified oracle")
        report["overlay_vectors"]=expected.count("pub fn test_")
        for name in ["run_delivered","run_presented"]:
            negative(cargo,report,name,"test","-p","exact-engine-worker","--lib","--","slice::")
        for name in ["wrong","failures"]:
            negative(cargo,report,name,"run","-q","-p","exact-engine-slice","--example","lane_slice",expected=expected)
        stock_controls(cargo,report,dest,target,(orig/"src/lib.rs").read_text(),code,expected)
    finally:
        shutil.copyfile(orig/"src/lib.rs",target/"src/lib.rs")
        (target/"build.rs").unlink(missing_ok=True)
