"""Replace the listed method bodies only, in the lane's scratch copy."""
import json, math, os, re, shutil
from pathlib import Path


def replace(src,name,body,after=""):
    start=src.index("fn "+name,src.index(after))
    pos=src.index("{",start)+1
    depth=len(src[src.rfind("\n",0,start)+1:start].split("pub")[0])
    end=src.index("\n"+" "*depth+"}",pos)
    return src[:pos]+"\n"+body+src[end:]


def build(s):
    s=replace(s,"fmt(","let mut bytes=vec![];wire::input(&mut bytes,self); render(f,&bytes,true)","impl Display for BuildInput")
    s=replace(s,"fmt(","render(f,&wire::pack(self),false)","impl Display for BuildRecord")
    s+="""
    mod wire {include!(env!("HOST_RECORD"));}
    fn render(f:&mut Formatter<'_>,src:&[u8],single:bool)->fmt::Result {
        let mut dst=vec![0;256];
        loop{
            let n=crate::k::host_build_text(src,single,false,&mut dst).unwrap();
            if n==-1{assert!(dst.len()<u32::MAX as usize);dst.resize((dst.len()*2).min(u32::MAX as usize),0);continue}
            assert!(n>=0);
            return f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
        }
    }
    """
    s=replace(s,"splice_range","""
        let v=crate::k::host_splice(before.as_bytes(),after.as_bytes()).unwrap();
        (v>>32) as usize..(v as u32) as usize""")
    s=replace(s,"changed","""
        let mut range=[0;4];
        match crate::k::host_changed(before.as_bytes(),after.as_bytes(),&mut range).unwrap(){
            0=>None,1=>Some(Self{file:file.into(),range:Some(range)}),_=>panic!("bad text")
        }""")
    s=replace(s,"without_timings(","""
        let mut result=self.clone();
        #[cfg(not(target_os="ios"))] {
            let mut tags=self.steps.iter().map(|s|s.elapsed_ms.is_some() as u8).collect::<Vec<_>>();
            let mut values=self.steps.iter().map(|s|s.elapsed_ms.unwrap_or_default()).collect::<Vec<_>>();
            assert!(crate::k::host_build_times(false,true,&mut tags,&mut values).unwrap());
            for ((s,t),v) in result.steps.iter_mut().zip(tags).zip(values) {
                s.elapsed_ms=(t!=0).then_some(v);
            }
        }
        result""")
    s=replace(s,"elapsed_ms(","""
        #[cfg(target_os="ios")]
        let value: Option<u64>=None;
        #[cfg(not(target_os="ios"))]
        let value=self.elapsed_ms;
        if crate::k::host_timings(cfg!(target_os="ios"),false,value.is_some()).unwrap(){value}else{None}""")
    return s


def launch(s):
    s=s.replace("collections::BTreeMap, ","").replace("BTreeMap<String, Carrier>","Bank")
    s=s.replace(".insert(name.into(),",".insert(name,")
    s=replace(s,"carries_in_place_style(","        self.0.carries(host,true)")
    s=replace(s,"carries(","        self.0.carries(host,false)")
    s=s.replace('format!("no carrier `{host}`; register it before launching")','launch_error(host,None)')
    a=s.index("        if copy.about().host != host")
    s=s[:a]+"""
        let refusal=launch_error(host,Some(&copy.about().host));
        if !refusal.is_empty(){return Err(refusal)}
"""+s[s.index("        Ok(copy)",a):]
    s=s[:s.index("fn design_path(")] + Path("oracle/adapter/revision.rs").read_text() + s[s.index("/// A carrier's in-memory"):]
    for method,mask,empty,after in [
        ("calls(",1,"None","impl Launched {"),("staged(",2,"None","impl Launched {"),
        ("staged_at(",4,"None","impl Launched {"),("replay_candidate(",8,"Ok(None)","impl Launched {"),
        ("replay_copy(",16,"Ok(None)","impl Host for Launched {")]:
        begin=s.index("{",s.index("fn "+method,s.index(after)))+1
        s=s[:begin]+f"\n        if self.operations()&{mask}==0{{return {empty}}}"+s[begin:]
    s=s.replace("Self::Plain(_) | Self::InPlace(_) | Self::Candidate(_) | Self::Staged(_) => None,", "_ => unreachable!(),")
    s=s.replace("Self::Plain(_) | Self::InPlace(_) => None,", "Self::Plain(_) | Self::InPlace(_) => unreachable!(),")
    s=s.replace("Self::InPlace(_) | Self::Staged(_) | Self::Scoped(_) | Self::StagedAt(_) => Ok(None),","_ => unreachable!(),")
    s+="\n"+Path("oracle/adapter/bank.rs").read_text()
    s=replace(s,"superseded_edit(","""
        let text=|field|crate::refusal_field("",verb,true,field);
        let refusal=Diagnostic::new(exact_diag::ids::SESSION_REFUSED,text(0))
            .lost(text(3)).fix(exact_diag::Fix::command(text(1),exact_diag::Applicability::None,["exact","help",verb]));
        Answer{at,result:Err(Box::new(refusal))}""")
    s=replace(s,"revision_of","""
        let mut dst=[0;16];
        assert!(crate::k::host_revision(design,source,&mut dst).unwrap());
        String::from_utf8(dst.into()).unwrap()""")
    s=replace(s,"apply(","""
        let mut dst=vec![0; (before.len()+self.written.len()).min(u32::MAX as usize)];
        let n=crate::k::host_apply(before.as_bytes(),self.was.as_bytes(),self.written.as_bytes(),
            self.after_sha256.as_bytes(),self.start as u64,&mut dst).unwrap();
        if n<0{return Err(format!("{} changed; re-read or revert it before undoing",self.file))}
        dst.truncate(n as usize);
        Ok(String::from_utf8(dst).unwrap())""","impl SourceSplice")
    return s[:s.index("fn sha256_hex")]+s[s.index("/// The exact bytes"):]


def selection(s):
    s+="\nmod packed {\n"+Path("oracle/adapter/identity.rs").read_text()+"\n}"
    s=replace(s,"fmt(","""
        let src=packed::pack(Some(self));
        let mut dst=vec![0; (src.len()*8+256).min(u32::MAX as usize)];
        let mut n=crate::k::host_identity(&src,&mut dst).unwrap();
        if f.alternate() && n>=0 {
            let mut buf=vec![0; (n as usize*24).min(u32::MAX as usize)];
            n=crate::k::host_pretty(&dst[..n as usize],&mut buf).unwrap();
            dst=buf;
        }
        assert!(n>=0);
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())""","impl std::fmt::Debug for Identity")
    s+="""
    fn keys(items:&[String])->Vec<u8>{
        let mut b=vec![];
        for k in items{b.extend((u32::try_from(k.len()).expect("K length exceeds u32")).to_le_bytes());b.extend(k.as_bytes());}
        b
    }
    fn mounted_error(node:&Mounted,reading:bool)->Result<(),String>{
        let code=crate::k::host_presented(node.node.is_some(),node.keys.is_some()).unwrap();
        let mut dst=[0;96];
        let n=crate::k::host_no_identity(code,reading,&mut dst).unwrap();
        if n==0{Ok(())}else{Err(String::from_utf8(dst[..n as usize].into()).unwrap())}
    }
    """
    s=replace(s,"fmt(","""
        let packed=keys(&self.keys);
        let mut dst=vec![0; (packed.len()+80).min(u32::MAX as usize)];
        let n=crate::k::host_mount(self.site,&packed,self.use_id.is_some(),self.use_id.unwrap_or(0),&mut dst).unwrap();
        assert!(n>=0);
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())""","impl std::fmt::Display for Mount")
    s=replace(s,"presented_node(","""
        mounted_error(&self.node,false)?;
        Ok(PresentedNode{node:self.node.node.unwrap(),site:self.node.site,keys:self.node.keys.clone().unwrap(),
            presented:self.presented_revision,source_revision:self.source_revision.clone()})""")
    s+="""
    fn select(clear:bool,found:Result<Found,Absence>,presented_revision:u64)->Result<Selection,String>{
        let (reason,node,keys)=match &found{
            Ok(v)=>(0,v.node.node.is_some(),v.node.keys.is_some()),
            Err(a)=>(*a as u32,false,false)
        };
        match crate::k::host_select(clear,found.is_ok(),reason,node,keys).unwrap(){
            tag@0..=3=>Ok(Selection::Absent{reason:[Absence::Unselected,Absence::NotMounted,Absence::Ambiguous,Absence::ForeignPublication][tag as usize]}),
            4|5=>Err(mounted_error(&found.unwrap().node,true).unwrap_err()),
            6=>{
                let Found{node,file,site,source_revision,..}=found.unwrap();
                Ok(Selection::Mounted(Selected{node,place:Place::at(file,&site),source_revision,presented_revision}))
            }
            _=>unreachable!(),
        }
    }
    """
    s=replace(s,"from_read(","        select(false,found,presented_revision)")
    s=replace(s,"unselected(","        select(true,Err(Absence::NotMounted),0).unwrap()")
    s=replace(s,"message(","""
        let mut dst=vec![0; (self.file.len()+self.from_revision.len()+self.to_revision.len()+160).min(u32::MAX as usize)];
        let n=crate::k::host_stale(self.reason==Stale::ComponentUse,self.file.as_bytes(),
            self.from_revision.as_bytes(),self.to_revision.as_bytes(),&mut dst).unwrap();
        assert!(n>=0);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()""")
    s=replace(s,"matches(","""
        crate::k::host_matches(self.site,node.site,self.node,node.node.unwrap_or_default(),
            node.node.is_some(),node.keys.is_some(),&keys(&self.keys),
            &keys(node.keys.as_deref().unwrap_or_default())).unwrap()""","impl PresentedNode")
    s=replace(s,"matches(","""
        let (tag,id,n)=match self{ Self::TestId(s)=>(0,s.as_str(),0),
            Self::Node(n)=>(1,"",*n), Self::Point(_)=>(2,"",0) };
        crate::k::host_target(tag,n,node.node.unwrap_or_default(),node.node.is_some(),
            node.test_id.is_some(),id.as_bytes(),node.test_id.as_deref().unwrap_or("").as_bytes()).unwrap()""","impl Target")
    tag="let tag=match self{Self::Select(_)=>0,Self::Deselect=>1,Self::Current=>2};"
    s=replace(s,"candidate(",tag+"""
        match crate::k::host_candidate(tag,selected.is_some()).unwrap(){
            1=>if let Self::Select(t)=self{Some(Candidate::Target(t.clone()))}else{unreachable!()},
            2=>selected.cloned().map(Candidate::Site), _=>None
        }""")
    s=replace(s,"change(",tag+"""
        match crate::k::host_change(tag,identity.is_some(),current.is_some(),
            &packed::pack(identity.as_ref()),&packed::pack(current)).unwrap(){
            1=>Some(None),2=>Some(identity),_=>None
        }""")
    return s


def lib(s):
    s=s.replace("    const LIMIT: usize = 16 * 1024 * 1024;", "")
    s=s.replace('#![forbid(unsafe_code)]','mod k { include!(env!("LANE_ABI")); }')
    s+="""
    fn refusal_field(host:&str,verb:&str,superseded:bool,field:u32)->String{
        let mut dst=vec![0; (host.len()+verb.len()+80).min(u32::MAX as usize)];
        let n=k::host_refusal(host.as_bytes(),verb.as_bytes(),superseded,field,&mut dst).unwrap();
        assert!(n>=0);dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()
    }
    """
    s=replace(s,"refusal(","""
        let text=|field|refusal_field(&self.host,verb,false,field);
        let fix=Fix::command(text(1),Applicability::None,["exact","help",verb]);
        Diagnostic::new(ids::CLI_HOST_UNSUPPORTED,text(0)).lost(text(3)).host_fact(&self.host,text(2)).fix(fix)""","impl About")
    s=replace(s,"same_request","""
        k::host_same_request(before.target.as_bytes(),before.method.as_bytes(),before.url.as_bytes(),
            &headers(&before.headers),&before.body,before.forced,
            after.target.as_bytes(),after.method.as_bytes(),after.url.as_bytes(),
            &headers(&after.headers),&after.body,after.forced).unwrap()""")
    a=s.index("pub fn read_reply(")
    s=s[:a]+Path("oracle/adapter/reader.rs").read_text()+s[s.index("\n}",a)+2:]
    s=s.replace('Err("state schema mismatch. Close and open the app on the current source.".into())','Err(problem(true))')
    s=replace(s,"resolve_column","""
        let mut tag=k::host_resolve(self.col.is_some(),self.col.unwrap_or(0),self.line,false,false,&[]).unwrap();
        if tag>>32==2 {
            let text=source(&self.file);
            tag=k::host_resolve(false,0,self.line,true,text.is_some(),text.unwrap_or("").as_bytes()).unwrap();
        }
        self.col=(tag>>32==1).then_some(tag as u32);
        self.col""")
    s=s.replace("self.schema == held","k::host_schema(self.schema.as_bytes(),held.as_bytes()).unwrap()")
    variants="Build State StyleTrace Open Press Type Back Scroll Clock Texts Url Requests Cancelled Reply Inspect PublishedSite SelectNode Selected Mounted MountedAt SetToken SetStyle Style Revisions ReplayDrafts Relaunch Close".split()
    arms=",".join("Self::"+v+"{..}=>"+str(i) for i,v in enumerate(variants))
    verbs=re.findall(r'=> "([a-z-]+)"',s[s.index("pub fn verb"):s.index("pub struct StateRead")])
    atoms=",".join('b"'+v+'"=>Some("'+v+'")' for v in dict.fromkeys(verbs))
    s=replace(s,"verb(","let tag=match self{"+arms+"};"+"""
        let mut buf=[0;16];
        let n=k::host_verb(tag,matches!(self,Self::Selected{property:Some(_),..}),&mut buf).unwrap();
        match &buf[..n as usize]{b""=>None,"""+atoms+",_=>unreachable!()}")
    tag="""let (tag,v)=match self {
        Self::Replied(v)=>(1,*v as u32), Self::ReplyCommitRefused{..}=>(2,0),
        Self::ReplyRefused{..}=>(3,0), Self::Opened(_)=>(0,0), _=>(4,0)};"""
    s=replace(s,"reply_verdict(",tag+"Verdict::ALL.get(k::host_verdict(tag,v).unwrap() as usize).copied()")
    s=replace(s,"admits_event(",tag+"k::host_admits(tag,v,matches!(self,Self::Opened(Ok(_)))).unwrap()")
    s=replace(s,"edit_reloaded(","""
        let mut pair=[0;2];
        if k::host_reload(matches!(self.result,Ok(Answered::StyleSet(_))),
            matches!(self.result,Ok(Answered::TokenSet(_))),at.applied,at.presented,&mut pair).unwrap(){
            if let Ok(Answered::StyleSet(value)|Answered::TokenSet(value))=&mut self.result{
                *value=Applied::Reopen;
                self.at=Revisions{applied:pair[0],presented:pair[1]};
            }
        }""")
    return s


def lease(s):
    start=s.index("    let text = String::from_utf8(out.stdout)")
    s=s[:start]+"""
    let mut bounds=[0;2];
    match crate::k::host_process(out.status.code().unwrap_or(-1) as u32,&out.stdout,&mut bounds).unwrap(){
        0=>Ok(None),
        1=>Ok(Some(std::str::from_utf8(&out.stdout[bounds[0] as usize..bounds[1] as usize]).unwrap().into())),
        2=>Err("cannot inspect lease holder; check ps".into()),
        _=>Err(String::from_utf8(out.stdout).unwrap_err().to_string()),
    }
"""+s[s.index("\n}",start):]
    start=s.index("        let key = resource.bytes()")
    s=s[:start]+"        let key=crate::k::host_lease_key(resource.as_bytes()).unwrap();\n"+s[s.index("        self.0.join(",start):]
    s=replace(s,"contention(","""
        let h=&self.holder;
        let mut dst=vec![0; (self.resource.len()+h.session.len()+h.app.len()+160).min(u32::MAX as usize)];
        let n=crate::k::host_contention(self.resource.as_bytes(),h.session.as_bytes(),h.app.as_bytes(),h.pid,
            self.expires_at_ms.is_some(),self.expires_at_ms.unwrap_or_default(),now_ms(),&mut dst).unwrap();
        assert!(n>=0);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()""")
    s=s.replace("    io,","")
    s=s[:s.index("    fn lock(")]+s[s.index("    fn path("):]
    s=s[:s.index("    fn read_live(")]+s[s.index("    pub fn list("):]
    s=replace(s,"read(","""
        let bytes=fs::read(path).map_err(|e|format!("{}: {e}",path.display()))?;
        decode(path,&bytes)""","impl Registry")
    s=replace(s,"alive(","""
        let p=process_identity(self.holder.pid)?;
        self.alive=k::host_alive(p.is_some(),p.as_deref().unwrap_or("").as_bytes(),self.holder.process.as_bytes()).unwrap();
        Ok(())""")
    s=replace(s,"claim(","""
        let (row,reclaimed,_)=self.drive(0,resource,Some(holder),ttl_ms,"",false)?;
        Ok(Claim{registry:self.clone(),lease:row.unwrap(),reclaimed,released:false})""")
    s=replace(s,"list(","""
        Ok(self.drive(2,"",None,None,"",false)?.2)""")
    s=replace(s,"release(","""
        self.registry.drive(1,self.resource(),None,None,&self.lease.token,self.released)?;
        self.released=true;
        Ok(())""")
    return s+"\n"+Path("oracle/adapter/lease.rs").read_text()


def stage(s):
    return s[:s.index("fn path(")]+Path("oracle/adapter/stage.rs").read_text()


def edit_timing(s):
    os.environ["HOST_VALUE"]=str(Path("oracle/adapter/value.rs").resolve())
    return Path("oracle/adapter/timing.rs").read_text()



def fault(src, entry, answer):
    """Enable an early return only in the copied adapter under test."""
    start = src.index("{", src.index("fn "+entry+"(")) + 1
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


def stock_controls(cargo, report, dest, target, orig, skips, expected):
    changes = {
        "start": ("k::host_timing(enabled, 0, true).unwrap()", "{let v=RESULT; if FAULT {0}else{v}}"),
        "finish": ("k::host_timing(start.is_some(), 1, true).unwrap()", "{let v=RESULT; if FAULT {0}else{v}}"),
        "without_timings": ("assert!(crate::k::host_build_times(false,true,&mut tags,&mut values).unwrap());",
                            "RESULT if FAULT {tags.fill(1);}"),
        "read": ("k::host_stage_read(&src, &mut buf, &mut time).unwrap()",
                 "{let v=RESULT; if FAULT && op==1 {0}else{v}}"),
        "candidate": ("crate::k::host_candidate(tag,selected.is_some()).unwrap()", "{let v=RESULT; if FAULT {0}else{v}}"),
        "revision_of": ("assert!(crate::k::host_revision(design,source,&mut dst).unwrap());",
                        "RESULT if FAULT {dst.fill(48);}"),
        "list": ("k::host_registry(op, 0, released as u32, true).unwrap()", "{let v=RESULT; if op==2 && FAULT {0}else{v}}"),
        "reply_verdict": ("k::host_verdict(tag,v).unwrap() as usize", "{let n=RESULT; if FAULT {usize::MAX}else{n}}"),
    }
    for f, entries in skips.items():
        path = Path("src")/(f.__name__+".rs")
        code, original = (target/path).read_text(), (orig/path).read_text()
        if f is stage:
            code += original[original.index("fn path("):original.index("pub fn write(")].replace("fn path(", "fn stock_path(")
            original = original.replace("fs::read(path(dir))", "fs::read(stock_path(dir))")
        if f is lease:
            code += "\nuse std::io; impl Registry {\n"+original[original.index("    fn lock("):original.index("    fn path(")]
            code += original[original.index("    fn read_live("):original.index("    pub fn list(")]+"}\n"
        (target/path).write_text(controls(code, original, {n:changes[n] for n,_ in entries}))
    assert set(changes)==set(report["skipped_k"])
    for name in changes:
        sensitivity(cargo, report, dest, name, ("run","-q","-p","exact-session-host","--example","lane_host"), expected)


def web_trace(cargo, dest, label, skip=None):
    """Unmodified web caller. Only the two readings of live clocks may vary."""
    log = dest / ("web-" + label + ".jsonl")
    log.unlink(missing_ok=True)
    env = dict(os.environ, EXACT_WEB_EDIT_TIMING=str(log))
    for key in ("EXACT_TOKEN_EDIT_PUBLICATIONS", "EXACT_TOKEN_EDIT_LARGE", "LANE_SKIP_K"):
        env.pop(key, None)
    receipt = dest / ("rows-" + label)
    receipt.unlink(missing_ok=True)
    env["LANE_ROWS"] = str(receipt)
    if skip:
        env["LANE_SKIP_K"] = skip
    test = "token_edit_publications"
    run = cargo("test", "-p", "exact-static-web", "--test", "token_edits",
                "--", "--exact", test, "--test-threads=1", env=env)
    assert run.returncode == 0 and "1 passed" in run.stdout, run.stdout[-1200:]
    lines = log.read_bytes() if log.exists() else b""
    if skip:
        assert not lines, (skip, len(lines))
        return []
    assert lines.endswith(b"\n"), "web caller produced no complete timings"
    if label == "overlay":
        assert receipt.read_bytes() == lines, "K timing row bytes differ from web file"
    trace = []
    for line in lines.splitlines():
        row = json.loads(line)
        assert set(row) == {"ms", "end", "stage", "work"}
        for field in ("ms", "end"):
            v = row[field]
            assert type(v) is float and math.isfinite(v) and v >= 0, row
        trace.append((row["stage"], row["work"]))
    return trace


def integrate(cargo,workspace,tree,crate,dest,report):
    os.environ["HOST_RECORD"]=str(Path("oracle/adapter/record.rs").resolve())
    orig=tree/crate
    target=workspace/crate
    os.environ["LANE_ABI"]=str(dest/"host.rs")
    expected_web = web_trace(cargo, dest, "stock")
    files=[build,launch,lib,selection,lease,stage,edit_timing]
    try:
        for f in files:
            path=Path("src")/(f.__name__+".rs")
            code=f((orig/path).read_text())
            skips={edit_timing:[("start","None"),("finish","()")],
                   build:[("without_timings","self.clone()")],
                   stage:[("read",'Err("skipped".into())')],
                   selection:[("candidate","None")],
                   launch:[("revision_of","String::new()")],
                   lease:[("list","Ok(Vec::new())")],
                   lib:[("reply_verdict","None")]}
            for name,answer in skips[f]:
                code=fault(code,name,answer)
            if f is edit_timing:
                site = "row = fields.expand(&row);"
                assert code.count(site)==1
                code=code.replace(site,site+"""
                    if let Some(p)=std::env::var_os("LANE_ROWS"){
                        std::fs::OpenOptions::new().create(true).append(true).open(p).unwrap()
                            .write_all(&row).unwrap();
                    }
                """)
            (target/path).write_text(code)
        (target/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native='+str(dest)+'");println!("cargo:rustc-link-lib=static=host");println!("cargo:rerun-if-changed='+str(dest/'libhost.a')+'");}')
        for pkg in ["exact-session-host","exact-session-host-engine"]:
            p=cargo("test","-p",pkg,"--no-fail-fast",check=False)
            (dest/(pkg+".log")).write_text(p.stdout+p.stderr)
            if p.returncode:
                raise RuntimeError((p.stdout+p.stderr)[-2500:])
            report[pkg]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",p.stdout)))
            print(pkg,report[pkg],flush=True)
        actual_web = web_trace(cargo, dest, "overlay")
        assert actual_web == expected_web, "web timing stages or work differ from stock"
        report["web_token_edit_publications"] = {"rows": len(actual_web), "exact_k_bytes": (dest/"rows-overlay").stat().st_size, "skips": []}
        for entry in ("start", "finish"):
            web_trace(cargo, dest, entry, skip=entry)
            report["web_token_edit_publications"]["skips"].append(entry)
        print("web token_edit_publications", len(actual_web), "timing rows", flush=True)
        module=Path(crate).name
        replay=cargo("run","-q","-p","exact-"+crate.replace("/","-"),"--example","lane_"+module)
        expected=Path("oracle/vectors.txt").read_text()
        if replay.stdout!=expected:
            (dest/"overlay-vectors.txt").write_text(replay.stdout)
            raise RuntimeError("adapter trace diverged from the unmodified oracle")
        report["overlay_vectors"]=expected.count("pub fn test_")
        for entries in skips.values():
            for name,_ in entries:
                negative(cargo,report,name,"run","-q","-p","exact-session-host","--example","lane_host",expected=expected)
        stock_controls(cargo,report,dest,target,orig,skips,expected)
    finally:
        for f in files:
            path=Path("src")/(f.__name__+".rs")
            shutil.copyfile(orig/path,target/path)
        (target/"build.rs").unlink(missing_ok=True)
