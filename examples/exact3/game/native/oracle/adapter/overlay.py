"""Install forwarding bodies only in the private build tree."""
import os, shutil, re
from pathlib import Path as P

def replace(text, start, end, replacement):
    i=text.index(start)
    j=text.index(end,i)
    return text[:i]+replacement+text[j:]

def overlay(root,work):
    stage=work/'overlay'
    game=stage/'game'
    # Keep relative fixture imports and every original test, including cfg tests.
    shutil.copytree(root/'game',game,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    for dep in root.iterdir():
        if dep.name not in ('game','.git','target'):
            (stage/dep.name).symlink_to(dep.resolve(),target_is_directory=dep.is_dir())
    native=game/'native'
    src=native/'src'
    # Embed generated bindings in a separate dependency. The consumer forbids unsafe.
    shim=game/'gn'
    shim.mkdir()
    (shim/'Cargo.toml').write_text('[package]\nname="gn"\nversion="0.0.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    bindings=(work/'abi/native.rs').read_text()
    def probe(m):
        return m[0]+"""
    std::thread_local!{static SEEN:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
    SEEN.with(|seen| if !seen.replace(true){
        if let Some(dir)=std::env::var_os("GN_TRACE"){
            use std::io::Write;
            let who=std::thread::current();
            let row=format!("{}\\n",who.name().unwrap_or("<unnamed>"));
            let mut log=std::fs::OpenOptions::new().append(true).create(true)
                .open(std::path::Path::new(&dir).join("%s")).unwrap();
            log.write_all(row.as_bytes()).unwrap();
        }
    });
""" % m[1]
    traced,n=re.subn(r'(?m)^    let st = unsafe \{ laser_(gn_\w+)\(.*?\) \};\n    LaserError::from_status\(st\)\?;',probe,bindings)
    assert n==len(re.findall(r'(?m)^pub fn gn_',bindings)) and n>0
    (shim/'lib.rs').write_text(traced)
    (shim/'build.rs').write_text('fn main(){println!("cargo:rerun-if-env-changed=GN_LIB");println!("cargo:rustc-link-search=native={}", std::env::var("GN_LIB").unwrap());println!("cargo:rustc-link-lib=static=gn");}\n')
    os.environ['GN_LIB']=str(work)
    with (native/'Cargo.toml').open('a') as f: f.write('\n[dependencies.gn]\npath="../gn"\n')
    lock=game/'Cargo.lock'
    s=lock.read_text()
    i=s.index('dependencies = [',s.index('name = "exact-game-native"'))+len('dependencies = [')
    s=s[:i]+'\n "gn",'+s[i:]+'\n[[package]]\nname = "gn"\nversion = "0.0.0"\n'
    lock.write_text(s)
    held=src/'held.rs'
    adapter=P('oracle/adapter/held.rs').read_text()
    s=replace(held.read_text(),'pub(crate) fn envelope(', 'fn hash(',adapter.split('pub fn frame_metrics')[0])
    s=replace(s,'pub fn frame_metrics(', 'pub fn write(',adapter[adapter.index('pub fn frame_metrics'):])
    held.write_text(s)
    install(src)
    # Build the native test targets at opt-level 0 with overflow checks
    # and debug assertions intact. Dependency profiles stay unchanged.
    cfg=game/'.cargo/config.toml'
    cfg.parent.mkdir(exist_ok=True)
    with cfg.open('a') as out:
        out.write('[profile.test.package.exact-game-native]\ndebug = 0\nopt-level = 0\n')
    if os.environ.get('GN_STAGE'):
        # Reuse compilation of a byte-identical, privately prebuilt tree.
        # Preserve timestamps only for identical inputs. Cargo owns its
        # fingerprints, dependency graph, link flags and target directory.
        built=P(os.environ['GN_STAGE']).parent/'prebuilt/game'
        for folder in [native/'src',native/'examples',shim]:
            for path in folder.rglob('*.rs'):
                prior=built/path.relative_to(game)
                if prior.is_file() and prior.read_bytes()==path.read_bytes():
                    shutil.copystat(prior,path)
    return game

def install(src):
    def body(file,start,end,implementation):
        path=src/file
        path.write_text(replace(path.read_text(),start,end,implementation+'\n'))
    body('world.rs','const NANOS_PER_SECOND:', '/// The one view',P('oracle/adapter/pacing.rs').read_text())
    body('window.rs','    let refresh = refresh.filter', '\n}', '''    match gn::gn_side_period(refresh.unwrap_or_default()).unwrap() {
        0 => None, n => Some(Duration::from_nanos(n))
    }''')
    body('metal.rs','    last.is_none_or(|at| now.', '\n}', '''    gn::gn_metal_restart(last.is_some(),now.saturating_duration_since(last.unwrap_or(now)).as_secs()).unwrap()''')
    body('durable.rs','    fn stopped(', '    fn record(', '')
    body('durable.rs','    pub(crate) fn replace(', '\n}', P('oracle/adapter/writer.rs').read_text())
    body('durable.rs','    match error.raw_os_error() {','\n}', '''    match gn::gn_os_error(error.raw_os_error().unwrap_or(0)).unwrap() {
        2 => Refusal::Quota{size}, _=>Refusal::Unavailable,
    }''')
    body('lib.rs','    pub fn parse(', '    /// Whether the run',P('oracle/adapter/command.rs').read_text())
    with (src/'lib.rs').open('a') as p:
        p.write(P('oracle/adapter/seeds.rs').read_text())
    names=P('oracle/adapter/names.rs').read_text()
    path,other=names.split('pub fn default_store')
    start,reload=other.split('fn encode_hex')
    body('durable.rs','fn file_name(', 'fn create_durable(',path)
    body('start.rs','pub fn default_store(', '/// A session with no world','pub fn default_store'+start)
    body('start.rs','let coded = error.as_bytes()', 'let reason =', 'let coded = gn::gn_start_coded(error.as_bytes()).unwrap();')
    body('reload.rs','fn encode_hex(', '/// Extracts a string','fn encode_hex'+reload)
    body('reload.rs','if line.len() > MAX_LINE_BYTES {','            let _ = writeln!', 'if !gn::gn_reload_limit(line.len() as u64).unwrap() {')
    body('window/pointer.rs','    pub fn take(window: W)', '#[cfg(test)]',P('oracle/adapter/pointer.rs').read_text())
    body('window.rs','        let before = self.state.2;', '        #[cfg(all(test, debug_assertions))]', '''        let mut dst=[0;2];
        let send=gn::gn_button(self.state.2,self.contact,button as u32,down,captured,&mut dst).unwrap();
        self.state.2=dst[0];
        self.contact=dst[1]!=0;
        match send {
            0=>return,
            1=>{},
            2=>self.forward(Event::Pointer(at,Phase::Down)),
            3=>self.forward(Event::Pointer(at,Phase::Up)),
            _=>unreachable!(),
        }''')
    body('world.rs','    fn observe(', '    /// Runs turns',P('oracle/adapter/turn.rs').read_text())
    body('display.rs','    let bgra = format ==','\n}', '''    let bgra=format==exact_gpu_device::Format::Bgra8Unorm;
    let at=match gn::gn_display_same(target,window,bgra).unwrap(){
        0=>return Ok(()),
        u32::MAX=>None,
        n=>Some(n-1)
    };
    Err(format!("the window's texture is not the picture ({} bytes against {}; first differing pixel {at:?}); fix: the blit",window.len(),target.len()))''')
    body('display.rs','            committed && (got[0]', '\n        };', '''            match gn::gn_display_poll(committed,reads,got[0].is_some(),armed,got[1].is_some()).unwrap(){
                0=>false,1=>true,2=>!shown(d),_=>unreachable!()
            }''')
    body('display.rs','        match self.device.restore(physical)', '\n    }', '''        let restored=self.device.restore(physical);
        match gn::gn_recover(tries,gives_up,restored.is_ok()).unwrap() {
            0=>{self.lost=(false,false,0);Ok(Shown::Lost(self.device.generation()))}
            4=>Err(gn_gpu_message(7,0,&restored.unwrap_err())),
            next=>{
                eprintln!("{}",gn_gpu_message(8,0,&restored.unwrap_err()));
                self.lost=(true,true,next);
                Ok(Shown::Again)
            }
        }''')
    body('vulkan/screen.rs','        let mut replies = self.device.poll();','\n    }',P('oracle/adapter/polling.rs').read_text())
    body('vulkan/screen.rs','        if loss.replacements >= 3','\n    }','''        let elapsed=|at|u64::try_from(now.duration_since(at).as_nanos()).unwrap_or(u64::MAX);
        match gn::gn_vulkan_due(loss.replacements.into(),elapsed(loss.since),elapsed(loss.last_try)).unwrap(){
            2=>Err(SURFACE_LOSS.into()),n=>Ok(n==1)
        }''')
    body('lib.rs','        !self.held || self.window', '\n    }', '''        gn::gn_displays(self.held,self.window,self.screenshot.is_some(),self.report.is_some()).unwrap()''')
    body('chosen.rs','    format!("{cause}: the host stays on wgpu")','\n}', '''    choice_line(3,&cause)
}
fn choice_line(selection:u32,text:&str)->String{
    let render=|dst:&mut[u8]|gn::gn_choice_line(selection,NAME.as_bytes(),text.as_bytes(),dst).unwrap() as usize;
    let mut buf=vec![0;render(&mut [])];
    render(&mut buf);
    String::from_utf8(buf).unwrap()''')
    body('chosen.rs','    if !bundle {','\n}', '''    if gn::gn_choice(bundle,false,false).unwrap()==0 {return (None,choice_line(0,""));}
    let result=native();
    match gn::gn_choice(bundle,true,result.is_ok()).unwrap(){
        2=>{
            let (screen,made)=result.unwrap();
            (Some(made),choice_line(2,&screen))
        }
        3=>(None,stay(result.err().unwrap())),
        _=>unreachable!(),
    }''')
    body('window/both.rs','    let ended = both.refused', '    finished(run', '''    let ended=match gn::gn_finished(both.refused.is_some(),native.is_some(),wgpu.is_some()).unwrap(){
        1=>both.refused.map(Err),2=>native.flatten(),3=>wgpu.flatten(),_=>None,
    };''')
    body('window/both.rs','        match (&mut $both.native', '\n    };', '''        match gn::gn_target($both.native.is_some(),$both.wgpu.is_some()).unwrap() {
            1=>{let $app=$both.native.as_mut().unwrap(); $given},
            2=>{let $app=$both.wgpu.as_mut().unwrap(); $given},
            _=>{}
        }''')
    body('shelf.rs','    let mut content', '/// A host that hands',P('oracle/adapter/shelf.rs').read_text())
    body('shelf.rs','        for p in rows.chunks_exact_mut', '        exact_game_2d::write_rows','        gn::gn_premultiply(&mut rows).unwrap();')
    body('held.rs','fn line(words:', 'const KEPT:',P('oracle/adapter/script.rs').read_text())
    body('durable.rs','        #[cfg(debug_assertions)]\n        let unresolved','    pub fn directory(',P('oracle/adapter/store.rs').read_text())
    body('durable.rs','        exact_game_durable::valid_name(name)?;', '\n    }','''        let (skip,fail)=self.faults();
        let dir=&self.dir;
        Self::blob(&self.dir,&self.lock,skip,fail,1,name,bytes,||self.writer.replace(&dir.join(file_name(name)),bytes,through),||{}).map(|_|())''')
    body('durable.rs','        exact_game_durable::valid_name(name)?;', '\n    }','''        Self::blob(&self.dir,&self.lock,false,false,2,name,&[],||unreachable!(),||{})''')
    body('durable.rs','        exact_game_durable::valid_name(name)?;', '\n    }','''        let (skip,fail)=self.faults();
        Self::blob(&self.dir,&self.lock,skip,fail,3,name,&[],||unreachable!(),||self.writer.record(Step::DirectoryFlush)).map(|_|())''')
    body('durable.rs','        let mut names = vec![];', '\n    }',P('oracle/adapter/list.rs').read_text())
    body('durable.rs','fn create_durable(', 'fn refused(','''fn gn_failure(status:u32,size:usize)->Refusal{
    match status {101=>Refusal::Unavailable,102=>Refusal::Quota{size},103=>Refusal::Fault,104=>Refusal::Name,_=>unreachable!()}
}
''')
    from .examples import install_examples
    install_examples(src.parent/'examples')
    body('metal.rs','    fn prepare(', '\n}\n\nfn presents_window',P('oracle/adapter/prepare.rs').read_text())
    body('metal.rs','    match apple_gpu {', '/// Why the Metal screen', '''    if gn::gn_metal_admit(true,apple_gpu).unwrap()==0 {Ok(())} else {Err(gn_notice(0,""))}
}
fn gn_notice(kind:u32,text:&str)->String{
    let emit=|dst:&mut [u8]|gn::gn_metal_notice(kind,cfg!(feature="wgpu"),text.as_bytes(),dst).unwrap();
    let mut bytes=vec![0;emit(&mut []) as usize];
    emit(&mut bytes);
    String::from_utf8(bytes).unwrap()
}
''')
    body('metal.rs','    match gpu {\n        Ok((true, _))', '\n}', '''    match gn::gn_metal_admit(gpu.is_ok(),gpu.as_ref().is_ok_and(|(apple,_)|*apple)).unwrap(){
        0=>None,
        1=>Some(gn_notice(1,&gpu.as_ref().unwrap().1)),
        _=>Some(gn_notice(2,gpu.as_ref().unwrap_err())),
    }''')
    body('metal.rs','    let fixed = |cause: String|','    match admitted(mac)', '''    let fixed=|cause:String|gn_notice(4,&cause);''')
    body('metal.rs','    let hash = exact_game_core::data::fnv1a(manifest);','\n}', '''    let mut file=[0;25];
    assert!(gn::gn_archive(manifest,&mut file).unwrap());
    Some(base.join(std::str::from_utf8(&file).unwrap()))''')
    body('vulkan.rs','    // Keep the driver', '\n}', '''    let render=|dst:&mut[u8]|gn::gn_vk_refusal(cause.as_bytes(),dst).unwrap() as usize;
    let mut bytes=vec![0;render(&mut [])];
    render(&mut bytes);
    String::from_utf8(bytes).unwrap()''')
    body('vulkan.rs','    let measured = driver.is_some_and','    let driver = driver.map_or_else', '''    let encode=|r:PopulationRow,d:DriverId|[r.0,r.1,r.2.as_raw() as u32,d.as_raw() as u32];
    let population=system.population().iter().flat_map(|&(r,d)|encode(r,d)).collect::<Vec<_>>();
    let candidate=driver.map(|d|encode(row,d)).unwrap_or_default();
    let measured=gn::gn_vulkan_measured(driver.is_some(),&candidate,&population).unwrap();''')
    body('start.rs','        let mut session = sized(seed);','\n}\n\n/// The default application-data',P('oracle/adapter/restore.rs').read_text())
    body('world.rs','    pub fn apply(&mut self, event:', '    /// Starts a live window',P('oracle/adapter/apply.rs').read_text())
    body('world.rs','        if !self.takes {','                match event {','''        let epoch=if let Event::Captured(epoch,_)=&event {Some(*epoch)}else{None};
        if !gn::gn_admit(self.takes,epoch.is_some(),epoch.unwrap_or(0),self.session.device_epoch()).unwrap(){
            return Ok(())
        }
        let device=match event {
            Event::Captured(_,event)=>{''')
    body('world.rs','                let paced = !by_ticks', '                let until = [until', '''                let paced=!by_ticks && self.display.paced();
                let now=time.now();
                let (tag,delay)=match next{
                    Next::Stop=>(0,Duration::ZERO),Next::Wait=>(1,Duration::ZERO),
                    Next::Frame=>(2,Duration::ZERO),Next::Sleep(wait)=>(3,wait)
                };
                let until=match gn::gn_wait(tag,by_ticks,paced,unpaced).unwrap(){
                    0=>return Ok(false),
                    1=>None,
                    2=>Some(now),
                    3=>{timer=Some(next_deadline(timer,now,period));timer}
                    4=>Some(now.saturating_add(delay)),
                    _=>unreachable!()
                };''')
    body('world.rs','                let hidden = |on:', '                while std::mem::take(&mut acquires)', '''                let mut acquires=gn::gn_acquire(false,false,false,next==Next::Wait,
                    self.session.nudged(),self.on.owed,self.on.closed,self.on.covered,self.on.minimised,
                    self.is(Seed::WaitsAfterEncode),by_ticks).unwrap();''')
    body('world.rs','                    acquires =\n', '                }\n                let frames', '''                    acquires=gn::gn_acquire(true,self.on.size.is_some(),stale,false,false,false,
                        self.on.closed,self.on.covered,self.on.minimised,false,false).unwrap();''')
    body('window.rs','    held || refused','\n}', '    gn::gn_stop_ends(held,refused).unwrap()')
    body('lib.rs','    #[cfg(debug_assertions)]\n    if command.reload_stdio', '\n}', '''    #[cfg(debug_assertions)]let reload=command.reload_stdio;
    #[cfg(not(debug_assertions))]let reload=false;
    match gn::gn_launch(cfg!(debug_assertions),reload,command.held,command.window,command.offscreen).unwrap(){
        #[cfg(debug_assertions)]
        1=>reload::run_stdio::<E,G>(&options,&command),
        2=>held::run_with::<E,G>(&options,&command)
            .and_then(|(mut world,drawn)|held::write(&command,&mut world,&drawn))
            .map(|out|print!("{out}")),
        3=>offscreen::<E,G>(options,command,started),
        4=>window::main_with_overlay::<E,G>(options,command,started,overlay),
        _=>unreachable!()
    }''')
    quote_arg='''(text:&str)->String{
    let size=gn::gn_quote(text.as_bytes(),&mut []).unwrap();
    let mut buf=vec![0;size as usize];
    assert_eq!(gn::gn_quote(text.as_bytes(),&mut buf).unwrap(),size);
    String::from_utf8(buf).unwrap()
}
'''
    body('held.rs','fn json_escape(', 'fn json_f32(', 'fn json_escape'+quote_arg)
    body('reload.rs','fn escape_json(', 'fn encode_hex(', 'fn escape_json'+quote_arg)
    body('reload.rs','fn json_str(', 'fn parse_held_list(',P('oracle/adapter/reload.rs').read_text())
    path=src/'reload.rs'
    s=path.read_text()
    s=s.replace('let reply: Result<String, String> = (|| match op.as_str() {','''let action=gn::gn_reload_op(op.as_bytes(),held,session.is_staged()).unwrap();
        let reply: Result<String, String> = (|| match action {
            12=>Err("cannot step while held or staged".into()),
            13=>Err("cannot enqueue live input while held or staged".into()),''')
    for i,key in enumerate('warm start hold carry adopt draw show resume step input forked'.split(),1):
        s=s.replace(f'"{key}" => {{',f'{i} => {{')
    s=s.replace('"end" => {','14 => {').replace('other => Err(format!("unknown O14 op: {other}"))','_ => Err(format!("unknown O14 op: {op}"))')
    s=re.sub('                if held \\|\\| session.is_staged\\(\\) \\{\\n                    Err[^\\n]+\\n                \\} else \\{','                {',s)
    s=re.sub('                held = (true|false);','                held = gn::gn_reload_hold(action).unwrap();',s)
    assert 'if held ||' not in s
    path.write_text(s)
    if 'pub fn gn_capture(' in (src.parents[1]/'gn/lib.rs').read_text():
        body('held.rs','        // Two u32 spans can fill', '\n    }',P('oracle/adapter/work.rs').read_text())
        body('held.rs','        while time.now() < deadline', '        Err("the frame was not shown',P('oracle/adapter/capture.rs').read_text())
        body('held.rs','        loop {\n            while let Some((at, line))', '\n    };\n    let mut frames = vec![];',P('oracle/adapter/capture_loop.rs').read_text())
    output=P('oracle/adapter/publication.rs').read_text()
    body('held.rs','fn hash(bytes:', 'fn read(path:', '''fn hash(bytes:&[u8])->u64{
        gn::gn_frame_hash(bytes).unwrap()
    }''')
    body('held.rs','fn json_f32(', '/// The report as JSON',output.split('fn write_capture(')[0])
    body('held.rs','fn write_capture(', '#[cfg(debug_assertions)]','fn write_capture('+output.split('fn write_capture(')[1])
    body('held.rs','    let truncated = total_entries', '    let mut parts:', '''    let limit=gn::gn_report_limit(total_entries as u64).unwrap() as usize;
    let truncated=limit<total_entries;''')
    body('held.rs','        let on_screen = l.is_finite()', '        format!(', '''        let on_screen=gn::gn_visible(pixels[0],pixels[1],&[l,t,r,b].map(f32::to_bits)).unwrap();''')
    s=(src/'held.rs').read_text()
    assert s.count('.take(MAX_REPORT_SEEN)')==1
    (src/'held.rs').write_text(s.replace('.take(MAX_REPORT_SEEN)', '.take(limit)'))

    body('world.rs','    summary: Summary,','    consumer: Option<', '''    summary: Summary,
    counts: gn::GnCounts,''')
    body('world.rs','            summary,','            consumer: None,','''            summary,
            counts: gn::GnCounts::default(),''')
    body('world.rs','        let mut requested = (false, 0);','        let (mut timer, mut next)', '''        let mut requested=gn::GnDemand::default();
        let mut publish=|world:&Self|{
            let wanted=(world.session.wants_pointer(),world.session.device_epoch());
            if gn::gn_publish_demand(&mut requested,wanted.0,wanted.1).unwrap(){request(wanted);}
        };''')
    body('world.rs','                    self.summary.ticks =','                    self.summary.period =','''                    let c=std::mem::take(&mut self.counts);
                    self.summary.turns=c.turns;
                    self.summary.idle=c.idle;
                    self.summary.frames=c.frames;
                    self.summary.resting=c.resting;
                    self.summary.ticks=self.session.next_tick().map_or(0,|t|t.0);''')
    body('world.rs','        let left =\n            |time:', '\n    }\n}',P('oracle/adapter/batch.rs').read_text())
    body('held.rs','use std::collections::BTreeMap;', '\n',P('oracle/adapter/groups.rs').read_text())
    body('held.rs','    let mut counts = BTreeMap::new();','    let join =','''    let counts=palette(drawn.picture.as_deref().unwrap_or_default());''')
    body('held.rs','    let colours = counts.iter()', '    let records =','''    let colours=counts.map(colour);''')
    body('held.rs','    let mut parts: BTreeMap', '        let [l, t, r, b]', '''    let owners=drawn.report.seen.iter().take(limit).map(|s|format_owner(&s.owner)).collect::<Vec<_>>();
    let (_,parts,_)=grouped(drawn.report.seen.iter().zip(&owners).map(|(s,owner)|(s.producer,owner.as_str())));
    let seen=drawn.report.seen.iter().zip(owners).zip(parts).map(|((s,owner),part)|{''')
    body('held.rs','    let mut counts = BTreeMap::new();','            format!(','''    let rejected=&drawn.report.rejected;
    let (ids,_,counts)=grouped(rejected.iter().map(|r|(r.producer,r.reason)));
    let rejections=ids.into_iter().zip(counts).map(|(id,count)|{
            let record=&rejected[id as usize];
            let (producer,code)=(record.producer,record.reason);''')
    body('window.rs','    keys: Vec<String>,','    #[doc(hidden)]','''    keys: Vec<u8>,
    pressed: gn::GnKeys,''')
    body('window.rs','            keys: vec![],','            seed,','''            keys: vec![],
            pressed: gn::GnKeys::default(),''')
    body('window.rs','        self.keys.retain(', '        self.forward(Event::Key(code, down))','''        let room=self.pressed.used as usize+4+code.len();
        if self.keys.len()<room {self.keys.resize(room,0);}
        assert!(gn::gn_key(&mut self.pressed,&mut self.keys,code.as_bytes(),down).unwrap());''')
    body('window.rs','        for code in self.keys.clone()', '        for &button in PointerButton::ALL', '''        loop {
            let start=gn::gn_key_next(&mut self.pressed,&self.keys).unwrap();
            if start==0 {break}
            let code=String::from_utf8(self.keys[start as usize..self.pressed.cursor as usize].to_vec()).unwrap();
            self.forward(Event::Key(code,true));
        }''')
    body('window.rs','        if !focused && !self.seeded(Seed::FocusKeepsButtons)', '        self.forward(Event::Focus(focused))','''        let keep=self.seeded(Seed::FocusKeepsButtons);
        if gn::gn_key_reset(&mut self.pressed,false,focused,keep).unwrap(){
            self.state.2=0;
            self.contact=false;
        }''')
    body('window.rs','        if suspended {\n            self.state.2', '        self.forward(Event::Suspend(suspended))','''        if gn::gn_key_reset(&mut self.pressed,true,suspended,false).unwrap(){
            self.state.2=0;
            self.contact=false;
        }''')
    body('display.rs','                match reply.body {\n                    ReplyBody::DeviceLost','            }\n            std::thread::yield_now()',P('oracle/adapter/submission.rs').read_text())
    body('display.rs','        let presented = self.device.presented().filter','\n    }','''        let (current,outcome)=match self.device.presented(){
            Some((at,p))=>(at==id,match p{ Presented::Shown=>0,Presented::Lost=>1,Presented::Again=>2,Presented::Device=>3 }),
            None=>(false,0)
        };
        Ok(match gn::gn_present(outcome,current,stale,pixels.is_some(),self.seeded(Seed::ReadbackDone)).unwrap(){
            0=>Shown::Done(pixels),
            1=>{self.renew()?;Shown::Again}
            2=>Shown::Again,
            3=>{self.lose();Shown::Again}
            _=>unreachable!()
        })''')
    with (src/'display.rs').open('a') as file:
        file.write('''
fn gn_gpu_message(kind:u32,index:u32,message:&str)->String{
    let emit=|dst:&mut [u8]|gn::gn_gpu_notice(kind,index,message.as_bytes(),dst).unwrap();
    let mut bytes=vec![0;emit(&mut []) as usize];
    emit(&mut bytes);
    String::from_utf8(bytes).unwrap()
}
''')
    body('lib.rs','        let mut all: Vec<f64> = summary.times', '        println!("{name}: 5%', '''        let all=summary.times.iter().map(|t|read(t).to_bits()).collect::<Vec<_>>();
        let mut result=[0;5];
        let mut keys=vec![0;all.len()];
        let mut indices=vec![0;all.len()];
        assert!(gn::gn_quantiles(&all,&mut keys,&mut indices,&mut result).unwrap());
        let [low,median,high,p99,max]=result.map(f64::from_bits);''')
    body('reload.rs','fn parse_held_list(', '/// Runs the `O14`',P('oracle/adapter/actions.rs').read_text())
