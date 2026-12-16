from pathlib import Path
import os, shutil, subprocess

def dependency(work):
    src=Path('vendor/ost/src')
    order='store model path refused account launch run'.split()
    (work/'ost.lsrk').write_text('\n'.join((src/(name+'.lsrk')).read_text() for name in order))
    subprocess.run([os.environ['LASER'],'build','ost.lsrk','--lean','--release','--emit-abi','.','--static-lib','libost.a'],cwd=work,check=True)

def bindings(site,work):
    dep=site/'engine/origin-start'
    os.environ['OST_LIB']=str(work)
    for p in Path('vendor/ost/adapter').glob('*.rs'):
        shutil.copy(p,dep if p.name=='build.rs' else dep/'src')
    crate=site/'session'
    lib=crate/'origin_bindings'
    lib.mkdir(exist_ok=True)
    (lib/'Cargo.toml').write_text('[package]\nname="ses_origin_bindings"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    shutil.copy(work/'origin.rs',lib/'lib.rs')
    from .audit import instrument
    instrument(lib)
    shutil.copy(work/'liborigin.a',lib)
    (lib/'build.rs').write_text('''fn main(){
    println!("cargo:rustc-link-search=native={}",env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=origin");
    println!("cargo:rerun-if-changed=liborigin.a");
}
''')
    p=crate/'Cargo.toml'
    p.write_text(p.read_text().replace('[dependencies]\n','[dependencies]\nses_origin_bindings = {path="origin_bindings"}\n',1))
    p=site/'Cargo.lock'
    s=p.read_text()
    at=s.index('dependencies = [',s.index('name = "exact-session"'))+len('dependencies = [')
    p.write_text(s[:at]+'\n "ses_origin_bindings",'+s[at:]+'\n[[package]]\nname = "ses_origin_bindings"\nversion = "0.1.0"\n')

def section(s,a,b,body):
    i=s.index(a)
    j=s.index(b,i+len(a))
    return s[:i]+body+s[j:]

def once(s,left,right):
    assert s.count(left)==1,left
    return s.replace(left,right)

def install(tree,work):
    site=work/'tree'
    bindings(site,work)
    src=tree/'session/src'
    dest=site/'session/src'
    s=(src/'origin.rs').read_text()
    s=section(s,'fn dangling_link(', 'pub(super) type PrepareLink','')
    s=section(s,"fn checked_app_id<'a>",'/// Pump the writer','')
    s=section(s,'pub(crate) fn rendered(', '/// 16 bytes',Path('oracle/adapter/paging.rs').read_text()+'\n'+Path('oracle/adapter/glue.rs').read_text()+'\n'+Path('oracle/adapter/host.rs').read_text()+'\n')
    s=once(s,'let compiled = match mode {','let tag=ses_origin_prepare(mode as u32,true).unwrap();\n        let compiled = match tag {')
    s=once(s,'CompileMode::Development | CompileMode::Authored =>','1 | 2 =>')
    s=once(s,'CompileMode::Verification =>','_ =>')
    s=once(s,'return Err("the app declares no origin collection; reopen it".into());','return Err(simple(21));')
    s=once(s,'matches!(mode, CompileMode::Authored)','tag==2')
    s=section(s,'        let cannot_open = |reason: &str| {','        Ok(Self {',
        '        validate_directory(&compiled.plan.declaration().name,&path)?;\n')
    s=once(s,'if prepared.has_app_sources() {','if ses_origin_start(prepared.has_app_sources(),false).unwrap()==1 {')
    s=once(s,'if !prepared.has_app_sources() {','if ses_origin_start(prepared.has_app_sources(),true).unwrap()==0 {')
    s=once(s,'panic!("the platform\'s secure source refused a key\'s 16 bytes: {why}");','panic!("{}",at(27,"",Path::new(""),&why.to_string()));')
    s=section(s,'    let cannot_open = |reason: &str| {','    #[cfg(test)]\n    let told', '''    let fail=|q:&mut SesRequest,why|failure(q,&name,&path,why,app,&app_id);
    let root=app.join(".exact");
    fn page(path:Option<&Path>, offset:u64)->(&[u8],bool){
        let bytes=path.unwrap_or(Path::new("")).as_os_str().as_bytes();
        let tail=&bytes[offset as usize..];
        let n=tail.len().min(u32::MAX as usize);
        (&tail[..n],n==tail.len())
    }
    let mut scan=SesTransportRoot::default();
    let mut choice=SesRootCheck::default();
    let mut base=Some(root.clone());
    let mut destination=None;
    let mut phase=0;
    let parent=loop {
        let (a,last_a)=page(base.as_deref(),scan.left.at);
        let (b,last_b)=page(destination.as_deref(),scan.right.at);
        match ses_origin_root(&mut scan,&mut choice,default_path,phase,a,b,last_a,last_b).unwrap(){
            4=>{destination=crate::canonical_destination(&path).ok();phase=if destination.is_some(){1}else{2};}
            3=>{base=root.canonicalize().ok();phase=if base.is_some(){1}else{2};}
            2=>continue,
            1=>break true,
            0=>break false,
            _=>unreachable!()
        }
    };
    let mut q=ses_origin_launch(1,1,parent,carried).unwrap();
    let mut prepare=Some(prepare_session);
    while q.op!=4 {
        let result=match q.op {
            1=>NativeDirectory::new(0,Default::default()).prepare_parent(&root.join(".gitignore")).map_err(|e|e.to_string()),
            2=>crate::ignore_session_root(&root).map_err(|e|e.to_string()),
            3=>prepare.take().unwrap()(),
            _=>unreachable!()
        };
        if let Err(why)=result { return Err(fail(&mut q,Ok(why))) }
        complete(&mut q,0)
    }
''')
    # Only the carrier start has an arm callback. The test launch helper
    # retains the original signature for callers in private tests.
    i=s.index('pub(crate) fn launch_prepared')
    j=s.index('    let PreparedCollection {',i)
    h=s[i:j]
    s=s[:i]+h+'''    drive_launch(inbox,tell,app,prepared,prepare_session,door,false)
}
'''+h.replace('pub(crate) fn launch_prepared','fn drive_launch').replace(') -> Result<Collected','    carried:bool,\n) -> Result<Collected')+s[j:]
    i=s.index('fn start_carried')
    j=s.index('    // The writer',i)
    s=s[:i]+s[i:j].replace('let engine = launch_prepared','let mut engine = drive_launch').replace('        door,','        door,true,')+s[j:]
    s=once(s,'    started: Started<Opened, Posts<D>>,','    started: Started<Opened, Posts<D>>,\n    request: SesRequest,')
    s=once(s,'        LAUNCH,','        Duration::from_millis(ses_origin_wait(true).unwrap()),')
    s=once(s,'    let refused = |why| rendered(app, &app_id, why);','')
    s=once(s,'starting.map_err(refused)?','starting.map_err(|why|fail(&mut q,Err(why)))?')
    s=section(s,'    let started = loop {','    let started = started.with_door', '''    complete(&mut q,0);
    let started = loop {
        if q.op==5 {
            let left=starting.deadline().saturating_duration_since(Instant::now());
            let event=match inbox.recv_timeout(left) {
                Ok(Msg::Collected)=>0,
                Err(mpsc::RecvTimeoutError::Timeout)=>1,
                Ok(_)=>2,
                Err(mpsc::RecvTimeoutError::Disconnected)=>return Err(fail(&mut q,Ok(String::new())))
            };
            complete(&mut q,event);
            continue
        }
        assert_eq!(q.op,6);
        starting=match starting.pump(){
            Progress::Waiting(next)=>{complete(&mut q,0);next},
            Progress::Ready(done)=>{complete(&mut q,1);break done},
            Progress::Refused(why)=>return Err(fail(&mut q,Err(why)))
        };
    };
    assert_eq!(q.op,7);
''')
    s=once(s,'Collected { started, wait: END }','Collected { started, request:q, wait: Duration::from_millis(ses_origin_wait(false).unwrap()) }')
    s=once(s,'    engine.post_released();\n    Ok(engine)','    engine.post_released();\n    complete(&mut engine.request,0);\n    Ok(engine)')
    s=once(s,'    carried::arm_session(&carrier, begun.tell.clone());','    assert_eq!(engine.request.op,9);\n    carried::arm_session(&carrier, begun.tell.clone());\n    complete(&mut engine.request,0);')
    s=s.replace('Ok(engine) => {','Ok(mut engine) => {').replace('let engine = launch_prepared(', 'let mut engine = launch_prepared(')
    s=s.replace('let _ = ready.send(Ok(()));','''assert_eq!(engine.request.op,8);
    let _ = ready.send(Ok(()));
    complete(&mut engine.request,0);
    assert_eq!(engine.request.op,10);''')
    s=once(s,'match engine.fixed().filter(|_| writes(&op)) {','''let fixed=engine.fixed();
    let allow=permits(fixed.is_some(),&op);
    match fixed.filter(|_| !allow) {''')
    s=section(s,'fn writes(op: &Op)', 'impl<D: Door> Collected<D>', '''#[cfg(test)]
fn writes(op:&Op)->bool{ !permits(true,op) }

fn permits(fixed:bool,op:&Op)->bool{
    use exact_studio::api::Op as Board;
    let (tag,inner)=match op {
        Op::SetStyle{..}=>(34,0), Op::EditStyle{..}=>(35,0),
        Op::EditToken{..}=>(36,0), Op::EditHostToken{..}=>(37,0),
        Op::UndoHost{..}=>(38,0), Op::Reopen(_)=>(32,0),
        Op::Sync(Question::SetToken{..})=>(8,4),
        Op::Studio{op:Board::Edit{..},..}=>(5,4),
        Op::Host{record,..}=>(39,host_tag(record)),
        _=>(0,0)
    };
    ses_origin_admit(fixed,tag,inner).unwrap()
}
''')
    s=once(s,'match engine.fixed() {','match engine.fixed().filter(|_| !ses_origin_admit(true,35,0).unwrap()) {')
    s=section(s,'            if self.started.outstanding == 0','                Ok(self.engine.counts()', '''            if ses_origin_drained(self.started.outstanding as u64,ended.unsaved as u64,ended.unstored_replies as u64,ended.store_close.is_some()).unwrap() {
''')
    s=once(s,'Err("the collection writer did not drain and close".into())','Err(simple(25))')
    s=once(s,'ended.waited.as_millis() as u64','ses_origin_end(ended.waited.as_secs(),ended.waited.subsec_nanos()).unwrap()')
    s=s.replace('Err(NO_REMAKE.into())','Err(simple(24))')
    # Rust's fixed method borrows a static constant. Generate the constant
    # from the K sentence at build time and keep it out of mutable storage.
    restart=subprocess.check_output([str(work/'restart')],text=True)
    s=section(s,'pub(crate) const NO_REMAKE:', '/// How long the start waits',
        'pub(crate) const NO_REMAKE: &str = '+restart+';\n\n')
    assert s.count('        self.post_released();')==9
    for n in range(9):
        s=s.replace('        self.post_released();',f'        if ses_origin_release({n}).unwrap(){{self.post_released();}}',1)
    (dest/'origin.rs').write_text(s)
    obs=(src/'origin/observed.rs').read_text()
    obs=section(obs,'        if !prepared.has_app_sources()', '        let app = app.to_owned()', '''        let mut opening=ses_origin_observed(prepared.has_app_sources(),carriers.module.is_some(),1).unwrap();
        match opening.action {
            1=>return Err(simple(22)),
            2=>return Err(simple(23)),
            3=>{},
            _=>unreachable!()
        }
        let module=carriers.module.unwrap();
''')
    obs=once(obs,'count: Cell::new(Some(count)),','count: Cell::new(Some(count)), state:Cell::new(ses_origin_bind(&mut opening).unwrap()),')
    obs=once(obs,'count: Cell<Option<O>>,','count: Cell<Option<O>>, state:Cell<SesOriginObserver>,')
    obs=once(obs,'if let Err(why) = started {','''if ses_origin_ready(&mut opening,started.is_err()).unwrap() {
                let why=started.unwrap_err();''')
    obs=once(obs,'if let Some(count) = self.count.take() {','''let mut state=self.state.get();
        let token=ses_origin_observe(&mut state).unwrap();
        self.state.set(state);
        if token!=0 {
            let count=self.count.take().unwrap();''')
    (dest/'origin/observed.rs').write_text(obs)
