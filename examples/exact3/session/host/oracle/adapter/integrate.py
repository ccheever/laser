"""Replace the listed method bodies only, in the lane's scratch copy."""
import os, re, shutil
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
            if n==-1{dst.resize(dst.len()*2,0);continue}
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
    s=s.replace("step.elapsed_ms = None;", """
        if !crate::k::host_timings(false,true,step.elapsed_ms.is_some()).unwrap(){
            step.elapsed_ms=None;
        }""")
    return s.replace("return self.elapsed_ms;", "return self.elapsed_ms.filter(|_|crate::k::host_timings(false,false,true).unwrap());")


def launch(s):
    s=replace(s,"revision_of","""
        let mut dst=[0;16];
        assert!(crate::k::host_revision(design,source,&mut dst).unwrap());
        String::from_utf8(dst.into()).unwrap()""")
    s=replace(s,"apply(","""
        let mut dst=vec![0;before.len()+self.written.len()];
        let n=crate::k::host_apply(before.as_bytes(),self.was.as_bytes(),self.written.as_bytes(),
            self.after_sha256.as_bytes(),self.start as u64,&mut dst).unwrap();
        if n<0{return Err(format!("{} changed; re-read or revert it before undoing",self.file))}
        dst.truncate(n as usize);
        Ok(String::from_utf8(dst).unwrap())""","impl SourceSplice")
    return s[:s.index("fn sha256_hex")]+s[s.index("/// The exact bytes"):]


def selection(s):
    s=replace(s,"message(","""
        let mut dst=vec![0;self.file.len()+self.from_revision.len()+self.to_revision.len()+160];
        let n=crate::k::host_stale(self.reason==Stale::ComponentUse,self.file.as_bytes(),
            self.from_revision.as_bytes(),self.to_revision.as_bytes(),&mut dst).unwrap();
        assert!(n>=0);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()""")
    s=replace(s,"matches(","""
        crate::k::host_matches(self.site,node.site,self.node,node.node.unwrap_or_default(),
            node.node.is_some(),node.keys.is_some(),&serde_json::to_vec(&self.keys).unwrap(),
            &serde_json::to_vec(&node.keys).unwrap()).unwrap()""","impl PresentedNode")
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
            &serde_json::to_vec(&identity).unwrap(),&serde_json::to_vec(&current).unwrap()).unwrap(){
            1=>Some(None),2=>Some(identity),_=>None
        }""")
    return s.replace("node.node.is_none() || node.keys.is_none()","crate::k::host_presented(node.node.is_some(),node.keys.is_some()).unwrap()!=0")


def lib(s):
    s=s.replace("    const LIMIT: usize = 16 * 1024 * 1024;", "")
    s=s.replace('#![forbid(unsafe_code)]','mod k { include!(env!("LANE_ABI")); }')
    s=replace(s,"same_request","""
        k::host_same_request(before.target.as_bytes(),before.method.as_bytes(),before.url.as_bytes(),
            &serde_json::to_vec(&before.headers).unwrap(),&before.body,before.forced,
            after.target.as_bytes(),after.method.as_bytes(),after.url.as_bytes(),
            &serde_json::to_vec(&after.headers).unwrap(),&after.body,after.forced).unwrap()""")
    start=s.index("        let end = chunk.iter()")
    stop=s.index("            return Err(io::Error",start)
    s=s[:start]+"""
        let step=k::host_reply(line.len() as u64,chunk).unwrap();
        let count=(step as u32) as usize;
        if step>>32==2 {
"""+s[stop:]
    s=s.replace("count == 0 || end.is_some()","step>>32==1")
    s=replace(s,"resolve_column","""
        self.col=self.col.or_else(||{
            let n=k::host_column(source(&self.file)?.as_bytes(),self.line).unwrap();
            (n!=0).then_some(n)
        });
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
    start=s.index("        let key = resource.bytes()")
    s=s[:start]+"        let key=crate::k::host_lease_key(resource.as_bytes()).unwrap();\n"+s[s.index("        self.0.join(",start):]
    s=replace(s,"contention(","""
        let h=&self.holder;
        let mut dst=vec![0;self.resource.len()+h.session.len()+h.app.len()+160];
        let n=crate::k::host_contention(self.resource.as_bytes(),h.session.as_bytes(),h.app.as_bytes(),h.pid,
            self.expires_at_ms.is_some(),self.expires_at_ms.unwrap_or_default(),now_ms(),&mut dst).unwrap();
        assert!(n>=0);
        dst.truncate(n as usize);
        String::from_utf8(dst).unwrap()""")
    s=s.replace("if old.resource != resource {","""let action=crate::k::host_claim(true,old.resource.as_bytes(),
            resource.as_bytes(),old.alive,old.expires_at_ms.is_some(),old.expires_at_ms.unwrap_or(0),now_ms()).unwrap();
            if action==2 {""")
    s=s.replace("old.alive && old.expires_at_ms.is_none_or(|t| t > now_ms())","action==3")
    s=s.replace("taken_at_ms.saturating_add(t)","crate::k::host_expiry(taken_at_ms,t).unwrap()")
    return s.replace("Registry::read(&path)?.token == self.lease.token","crate::k::host_release(false,true,self.lease.token.as_bytes(),Registry::read(&path)?.token.as_bytes(),false,false).unwrap()==1")


def stage(s):
    s=replace(s,"read(","""
        let src=fs::read(path(dir)).map_err(|e|e.to_string())?;
        let mut name=vec![0;src.len()];
        let mut clock=[0];
        let n=crate::k::host_stage_read(&src,&mut name,&mut clock).unwrap();
        if n<0{return Err("invalid stage JSON".into())}
        name.truncate(n as usize);
        Ok(Stage{name:String::from_utf8(name).unwrap(),started_at_ms:clock[0]})""")
    s=s.replace('dir.with_file_name(format!("{name}.open-stage.json"))','''let mut dst=vec![0;name.len()+32];
    let n=crate::k::host_stage_path(name.as_bytes(),false,&mut dst).unwrap();
    dir.with_file_name(std::str::from_utf8(&dst[..n as usize]).unwrap())''')
    s=s.replace("serde_json::to_vec(&stage).map_err(|e| e.to_string())?",'''{
        let mut dst=vec![0;stage.name.len()*6+96];
        let n=crate::k::host_stage_json(stage.name.as_bytes(),stage.started_at_ms,&mut dst).unwrap();
        assert!(n>=0);
        dst.truncate(n as usize);
        dst
    }''')
    return s.replace("if path(dir).exists()", "if crate::k::host_stage(3,1,path(dir).exists()).unwrap()==2")


def edit_timing(s):
    s=s.replace('std::env::var_os("EXACT_WEB_EDIT_TIMING").map(|_| Instant::now())','(crate::k::host_timing(std::env::var_os("EXACT_WEB_EDIT_TIMING").is_some(),0,true).unwrap()==1).then(Instant::now)')
    start=s.index("    let row =")
    s=s[:start]+'''    let work=serde_json::to_vec(&work).unwrap();
    let mut buf=vec![0;work.len()+stage.len()*6+200];
    let n=crate::k::host_timing_json(stage.as_bytes(),&work,elapsed_ms/1000.0,
        std::time::SystemTime::UNIX_EPOCH.elapsed().expect("system clock").as_secs_f64(),&mut buf).unwrap();
    let row=std::str::from_utf8(&buf[..n as usize]).unwrap();
'''+s[s.index("    let mut file ="):]
    return s.replace('writeln!(file,','write!(file,').replace("as_secs_f64() * 1000.0","as_secs_f64()").replace("elapsed_ms/1000.0","elapsed_ms")


def integrate(cargo,workspace,lane,crate,dest,report):
    os.environ["HOST_RECORD"]=str(Path("oracle/adapter/record.rs").resolve())
    orig=lane/"rust"/crate
    target=workspace/crate
    os.environ["LANE_ABI"]=str(dest/"host.rs")
    files=[build,launch,lib,selection,lease,stage,edit_timing]
    try:
        for f in files:
            path=Path("src")/(f.__name__+".rs")
            (target/path).write_text(f((orig/path).read_text()))
        (target/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native='+str(dest)+'");println!("cargo:rustc-link-lib=static=host");println!("cargo:rerun-if-changed='+str(dest/'libhost.a')+'");}')
        for pkg in ["exact-session-host","exact-session-host-engine"]:
            p=cargo("test","-p",pkg,"--no-fail-fast",check=False)
            (dest/(pkg+".log")).write_text(p.stdout+p.stderr)
            if p.returncode:
                raise RuntimeError((p.stdout+p.stderr)[-2500:])
            report[pkg]=sum(map(int,re.findall(r"test result: ok. (\d+) passed",p.stdout)))
            print(pkg,report[pkg],flush=True)
        module=Path(crate).name
        replay=cargo("run","-q","-p","exact-"+crate.replace("/","-"),"--example","lane_"+module)
        expected=Path("oracle/vectors.txt").read_text()
        if replay.stdout!=expected:
            (dest/"overlay-vectors.txt").write_text(replay.stdout)
            raise RuntimeError("adapter trace diverged from the unmodified oracle")
        report["overlay_vectors"]=expected.count("pub fn test_")
    finally:
        for f in files:
            path=Path("src")/(f.__name__+".rs")
            shutil.copyfile(orig/path,target/path)
        (target/"build.rs").unlink(missing_ok=True)
