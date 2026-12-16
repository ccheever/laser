"""Install shims only in the scratch workspace. Leave test modules byte-identical."""
import ast
import os
import shutil
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
tree = Path(os.environ['RUST_TREE']).resolve()
stage = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'ga-overlay'
src = stage/'game/android/src'

def body(text, name, replacement, after=''):
    start=text.index('{',text.index('fn '+name,text.index(after)))
    depth=1
    end=start
    while depth:
        end+=1
        depth+=(text[end]=='{')-(text[end]=='}')
    return text[:start+1]+'\n'+replacement+'\n'+text[end:]

def swap(text, old, new):
    assert text.count(old)==1,old
    return text.replace(old,new)

def prepare(work):
    stage.mkdir(exist_ok=True)
    for path in tree.iterdir():
        if path.name not in ['game','.git','target'] and not (stage/path.name).exists():
            (stage/path.name).symlink_to(path)
    (stage/'game').mkdir(exist_ok=True)
    for path in (tree/'game').iterdir():
        dest=stage/'game'/path.name
        if path.name not in ['android','target'] and not dest.exists():
            if path.is_file(): shutil.copy2(path,dest)
            else: dest.symlink_to(path)
    shutil.copytree(tree/'game/android',src.parent,dirs_exist_ok=True)
    for path in here.glob('*.rs'):
        shutil.copyfile(path,src/path.name)
    lib=(src/'lib.rs').read_text()
    lib=swap(lib,'#![forbid(unsafe_code)]','''#![deny(unsafe_code)]
#[allow(unsafe_code,dead_code,unused_imports)]
mod k {
    include!("bindings.rs");
}''')
    (src/'lib.rs').write_text(lib)
    shutil.copyfile(work/'abi/api.rs',src/'bindings.rs')
    (src.parent/'build.rs').write_text('''fn main() {
    println!("cargo:rerun-if-env-changed=GA_ARCHIVE");
    println!("cargo:rustc-link-search=native={}",std::env::var("GA_ARCHIVE").unwrap());
    println!("cargo:rustc-link-lib=static=ga");
}''')
    os.environ['GA_ARCHIVE']=str(work)
    keys(src)
    save=src/'save.rs'
    original=(tree/'game/android/src/save.rs').read_text()
    save.write_text(save.read_text()+original[original.rindex('#[cfg(test)]'):])
    path=src/'input.rs'
    original=(tree/'game/android/src/input.rs').read_text()
    prefix=original[:original.index('#[derive(Clone, Copy, Debug)]\nstruct ActivePointer')]
    path.write_text(prefix+path.read_text()+original[original.rindex('#[cfg(test)]'):])
    adapt()
    for path in (tree/'game/android').rglob('*.rs'):
        if 'tests' in path.parts or path.name.endswith('_tests.rs'):
            assert (src.parent/path.relative_to(tree/'game/android')).read_bytes()==path.read_bytes()
    return stage/'game'

def adapt():
    product()
    surface()
    carrier()
    hosted()
    readings()
    example()

def surface():
    path=src/'vulkan.rs'
    code=body(path.read_text(),'select_capabilities','Capabilities(crate::k::ga_caps(supported.0).unwrap())')
    code=body(code,'detach_surface<D:', '''
    let mut q=0;
    let mut failed=false;
    let mut error=None;
    loop {
        q=crate::k::ga_detach(*attached,q,failed).unwrap();
        failed=match q {
            0|1=>{*attached=false; return Ok([Closure::Released,Closure::DeviceLost][q as usize]);}
            2=>return Err(Refusal(error.unwrap())),
            3|5=>d.is_lost(),
            4=>{error=d.detach_surface(SURFACE).err();error.is_some()}
            _=>unreachable!()
        };
    }''')
    a=code.index('    #[cfg(target_os = "android")]\n    fn attach_owner')
    b=code.index('\n}',a)
    code=code[:a]+'''
    fn target(&self,d:&mut PacedVulkanDevice,owner:Option<&Owner>,pixels:[u32;2])->Result<SurfaceId,Refusal>{
        let q=crate::k::ga_target(cfg!(target_os="android"),owner.is_none(),pixels[0],pixels[1]).unwrap();
        let id=SurfaceId(q.id);
        let extent=size([q.width,q.height]);
        match q.op {
            #[cfg(not(target_os="android"))]
            1=>d.offscreen_target(id,extent),
            #[cfg(target_os="android")]
            2=>d.attach_android_surface(id,extent,ANDROID_FORMAT,&(self.window)(owner.unwrap())),
            #[cfg(target_os="android")]
            3=>d.resize_window(id,extent),
            _=>unreachable!()
        }.map_err(Refusal)?;
        Ok(id)
    }'''+code[b:]
    code=body(code,'attach(','''
        let result=self.target(d,Some(window.owner()),pixels);
        self.attached=crate::k::ga_surface(self.attached,0,result.is_ok()).unwrap();
        result''')
    code=body(code,'resize(','''
        let result=self.target(d,None,pixels);
        self.attached=crate::k::ga_surface(self.attached,1,result.is_ok()).unwrap();
        result.map(drop)''')
    code=body(code,'fits(', 'crate::k::ga_surface(self.attached,2,true).unwrap()')
    code=body(code,'close_lost(', 'self.attached=crate::k::ga_surface(self.attached,3,true).unwrap();')
    path.write_text(code)

def carrier():
    path=src/'host.rs'
    code=swap(path.read_text(),'saves.last_written().seq.saturating_add(1)','crate::k::ga_sequence(saves.last_written().seq,true).unwrap()')
    code=swap(code,'self.next_seq += 1;', '''
        if self.next_seq==u64::MAX { self.next_seq+=1; }
        else {self.next_seq=crate::k::ga_sequence(self.next_seq,false).unwrap();}''')
    code=swap(code,'use std::collections::VecDeque;','')
    code=swap(code,'outputs: VecDeque<Output>,','outputs: [Option<Output>; OUTPUTS],')
    code=swap(code,'dropped: u64,','order: crate::k::GaOutputs,')
    code=swap(code,'outputs: VecDeque::with_capacity(OUTPUTS),','outputs: std::array::from_fn(|_|None),')
    code=swap(code,'dropped: 0,','order: Default::default(),')
    code=body(code,'outputs(','''
        (0..self.order.count).map(|i|{
            self.outputs[crate::k::ga_slot(self.order,i).unwrap() as usize].as_ref().unwrap()
        })''')
    code=body(code,'take_outputs(','''
        let old=crate::k::ga_drain(&mut self.order).unwrap();
        (0..old.count).map(|i|{
            self.outputs[crate::k::ga_slot(old,i).unwrap() as usize].take().unwrap()
        }).collect()''')
    code=body(code,'dropped_outputs(', 'self.order.dropped')
    a=code.index('        if self.outputs.len() == OUTPUTS {')
    b=code.index('self.outputs.push_back(value);',a)+len('self.outputs.push_back(value);')
    code=code[:a]+'''        let slot=crate::k::ga_keep(&mut self.order).unwrap();
        self.outputs[slot as usize]=Some(value);'''+code[b:]
    path.write_text(code)
    path=src/'pump.rs'
    code=swap(path.read_text(),'if self.overflow == 0 {','if !crate::k::ga_overflow(self.overflow as u64).unwrap() {')
    code=swap(code,'impl Pictured {','''fn picture_packet(first: FirstPicture) -> crate::k::GaPicture {
    first.map(|(id,p)|crate::k::GaPicture{id:id.0,kind:p as u32+1}).unwrap_or_default()
}
fn picture_kind(kind:u32)->Option<Pictured>{
    [None,Some(Pictured::Presented),Some(Pictured::Queued)][kind as usize]
}
impl Pictured {''')
    code=body(code,'latch(','''
    let Reading::Picture{id,outcome,..}=reading else{return};
    let kind=match outcome{
        Presentation::Presented{..}=>1,Presentation::NotReported=>2,Presentation::PresentSkipped=>0
    };
    let next=crate::k::ga_picture(picture_packet(*first),id.0,kind).unwrap();
    *first=picture_kind(next.kind).map(|p|(SubmissionId(next.id),p));
''')
    code=body(code,'settled(','''picture_kind(crate::k::ga_settled(picture_packet(first),unsettled.is_some(),unsettled.map_or(0,|x|x.0)).unwrap())''')
    code=swap(code,'''edge.edge != Lifecycle::Destroy
                    && (edge.input_ns < at || (!loss && edge.input_ns == at))''',
              '''crate::k::ga_edge(edge.edge == Lifecycle::Destroy,edge.input_ns,at,loss).unwrap()''')
    code=swap(code,'held.shell.end_requested() && !held.ending','crate::k::ga_lease(held.shell.end_requested(),held.ending).unwrap()')
    code=swap(code,'!self.stopped && !self.destroyed && !self.held.is_empty()','crate::k::ga_drive(self.stopped,self.destroyed,!self.held.is_empty()).unwrap()')
    a=code.index('            let deadline = match next')
    b=code.index('\n        }\n    }\n}',a)
    code=code[:a]+'''            let (sleep,at,now)=match next{
                Next::Sleep(HostTime(at))=>(true,at,mount.host().monotonic().0),
                Next::Rest=>(false,0,0),
                Next::Frame=>continue,
            };
            let waiting=!self.outbox.is_empty() || self.input.waiting()!=0
                || (!self.removals.is_empty() && !self.idle()) || has_unsent_posts;
            let wait=crate::k::ga_wait(sleep,at,now,audio_retry.is_some(),
                audio_retry.map_or(0,|d|d.as_nanos().min(u64::MAX as u128) as u64),waiting).unwrap();
            if !sleep && audio_retry.is_none() && !waiting {std::thread::park();}
            else {std::thread::park_timeout(Duration::from_nanos(wait));}'''+code[b:]
    path.write_text(counters(code))

def hosted():
    path=src/'hosted.rs'
    code=path.read_text()
    start=code.index('    let found = match name')
    end=code.index('    found.ok_or_else',start)
    code=code[:start]+'''    let found=games.iter().find(|g|crate::k::ga_choose(name.unwrap_or_default().as_bytes(),g.name.as_bytes(),name.is_some()).unwrap());
'''+code[end:]
    start=code.index('            let mut world = match hosted_with_assets')
    end=code.index('                Made::Ready',start)
    code=code[:start]+'''            let mut world = None;
            let mut made = None;
            let mut prepare = Some(prepare);
            let mut step = 0;
            loop {
                step=crate::k::ga_make(step,hosted_with_assets.is_some(),bundle_sha256.is_some()).unwrap();
                match step {
                    1=>world=Some(hosted(args,bundle)?),
                    2=>world=Some(hosted_with_assets.unwrap()(args,bundle,assets,capabilities)?),
                    3=>world=Some(world.take().unwrap().with_bundle_sha256_hex(bundle_sha256.unwrap())?),
                    4=>prepare.take().unwrap()(world.as_mut().unwrap()),
                    5=>made=Some(world.take().unwrap().into_made(kept,now)?),
                    6=>break,
                    _=>unreachable!()
                }
            }
            Ok(match made.unwrap() {
'''+code[end:]
    code=body(code,'host_facts(','''
        let [l,t,r,b]=facts.safe_area;
        let f=crate::k::ga_host_facts(facts.points[0],facts.points[1],facts.density,l,t,r,b).unwrap();
        ViewFacts{points:[f.x,f.y],scale:f.scale,safe:[f.top,f.right,f.bottom,f.left]}
''')
    a=code.index('            event: DeviceEvent::Pointer(At {')
    b=code.index('        AndroidEvent::PadRemoved',a)
    code=code[:a]+'''            event: {
                let p=crate::k::ga_pointer(points[0],points[1]).unwrap();
                DeviceEvent::Pointer(At{view:exact_game_core::ViewId(p.view),at:[p.x,p.y],origin:[p.origin;2],ratio:p.ratio,phase})
            },
        },
'''+code[b:]
    code=swap(code,'device as u32, Pad::Left','crate::k::ga_device(device,true).unwrap(), Pad::Left')
    code=code.replace('device.max(0) as u32','crate::k::ga_device(device,false).unwrap()')
    code=swap(code,'Pad::standard_axis(axis, value)','Pad::Axis(axis,f32::from_bits(crate::k::ga_axis(axis as u32,value.to_bits()).unwrap()))')
    a=code.index('struct Ring<T>')
    b=code.index('impl Readings {',a)
    code=code[:a]+(here/'ring.in').read_text()+code[b:]
    code=swap(code,'self.readings.0.borrow().written','self.readings.0.borrow().history.written')
    code=swap(code,'!out.commands.is_empty() || answer.picture.is_some()','crate::k::ga_observe(!out.commands.is_empty(),answer.picture.is_some()).unwrap()')
    path.write_text(code)

def readings():
    path=src/'readings.rs'
    code=path.read_text()
    code=swap(code,'format!("{game}.ticks")','crate::save::leaf(game,25,Default::default())')
    code=swap(code,'format!("{game}.readings")','crate::save::leaf(game,26,Default::default())')
    flag='any(feature = "readings", all(test, target_os = "linux"))'
    code=swap(code,'if named.len() > NAMED {', f'''let decision=crate::k::ga_readings(named.len() as u64,cfg!({flag})).unwrap();
        if decision==1 {{''')
    code=swap(code,'if !named.is_empty() {','if decision==2 {')
    a=code.index('        let named = text')
    b=code.index('        Self::new(named)',a)
    code=code[:a]+'''        let mut slots=[0;NAMED];
        let packet=crate::k::ga_ticks(text.as_bytes(),&mut slots).unwrap();
        let n=packet.count as usize;
        match packet.status {
            0=>Self::new(slots[..n].to_vec()),
            3=>{
                let index=&text[packet.start as usize..packet.end as usize];
                Err(Refusal(format!("{} names the tick {index:?}; fix: write tick indices",path.display())))
            }
            5=>Err(Refusal(format!("{n} ticks named; fix: name at most {NAMED}"))),
            _=>unreachable!()
        }'''+code[b+len('        Self::new(named)'):]
    code=swap(code,"""                if sample.hash.is_some() {
                    hashes.push(sample);
                }""", "                hashes.append(sample,true);")
    code=body(code,'text(','''
    let mut text=String::new();
    let mut emit=|kind,a,b,c,present|{
        let mut buf=[0;96];
        let n=crate::k::ga_line(kind,a,b,c,present,&mut buf).unwrap();
        text.push_str(std::str::from_utf8(&buf[..n as usize]).unwrap());
    };
    for f in &self.frames {emit(0,f.index,f.frame_ns,f.through_submit_ns,f.picture);}
    #[cfg(FEATURE)]
    {
        for t in &self.ticks {emit(1,t.tick_index,t.duration_ns,t.hash.unwrap_or_default(),t.hash.is_some());}
        for t in &self.hashes {emit(2,t.tick_index,0,t.hash.unwrap_or_default(),t.hash.is_some());}
        emit(3,self.frames_overwritten,self.ticks_overwritten,self.hashes_overwritten,true);
    }
    #[cfg(not(FEATURE))]
    emit(3,self.frames_overwritten,0,0,false);
    text'''.replace('FEATURE',flag))
    path.write_text(code)

def example():
    lib=src/'lib.rs'
    lib.write_text(swap(lib.read_text(),'mod k {','#[doc(hidden)] pub mod k {'))
    path=src.parent/'examples/bake_shaders.rs'
    code=body(path.read_text(),'find_game(','''
    match exact_game_android::k::ga_game(name.as_bytes()).unwrap(){
        1=>Ok(bake::drift()),2=>Ok(bake::greybox()),
        _=>Err(format!("unknown game `{name}`; use drift or greybox"))
    }''')
    a=code.index('    if args.first()')
    b=code.index('        for raw_path')
    code=code[:a]+(here/'bake.in').read_text()+code[b:]
    a=code.index('    if args.first()')
    b=code.index('        let game = match find_game',a)
    code=code[:a]+'''    if plan.mode==2 {
        let name=&args[plan.game as usize-1];
        let out=std::path::PathBuf::from(&args[plan.path as usize-1]);
        let meta_path=plan.meta.checked_sub(1).map(|i|std::path::PathBuf::from(&args[i as usize]));
'''+code[b:]
    a=code.index('    if args.len() != 1')
    b=code.index('    let directory',a)
    path.write_text(code[:a]+code[b:])

def counters(code):
    code=swap(code,'use crate::pressure::PressureTracker;', 'use crate::k::GaPressure;')
    code=swap(code,'pressure: PressureTracker,','pressure: GaPressure,')
    code=swap(code,'pressure: PressureTracker::new(api_level),','pressure: GaPressure{api:api_level,..Default::default()},')
    import re
    a=code.index('    /// Notices posted since')
    b=code.index('    /// Set by every wake',a)
    code=code[:a]+code[b:]
    code=swap(code,'    next: u64,','    state: crate::k::GaCarrier,')
    a=code.index('            posted: 0,')
    b=code.index('            woken:',a)
    code=code[:a]+code[b:]
    code=swap(code,'            next: 0,','            state: crate::k::ga_carrier(&Default::default(),0).unwrap(),')
    code=swap(code,'    /// `api_level` chooses','''    fn charge(&mut self,op:u32) {
        self.state=crate::k::ga_carrier(&self.state,op).unwrap();
    }
    /// `api_level` chooses''')
    code=swap(code,'self.next += 1;', 'self.charge(1);')
    code=swap(code,'self.posted = 0;', 'self.charge(8);')
    a=code.index('/// One thing for the mount')
    b=code.index('/// Carries each',a)
    code=code[:a]+"""use crate::k::{GaNotice,GaDispatch,ga_post,ga_front,ga_finish};
""" +code[b:]
    a=code.index('    outbox: VecDeque')
    b=code.index('    /// Set by every wake',a)
    code=code[:a]+"""    index: GaDispatch,
    rows:Vec<GaNotice>,
    retry:Vec<GaNotice>,
    pads:Vec<u32>,
"""+code[b:]
    a=code.index('            outbox: VecDeque')
    b=code.index('            woken:',a)
    code=code[:a]+"""            index: Default::default(),rows:Vec::new(),retry:Vec::new(),pads:Vec::new(),
"""+code[b:]
    a=code.index('    /// Moves the adapter')
    b=code.index('    /// The batch',a)
    code=code[:a]+(here/'dispatch.in').read_text()+code[b:]
    code=swap(code,'self.outbox.len()','(self.index.output.end-self.index.output.first) as usize')
    code=swap(code,'self.removals.len()','(self.index.retry.end-self.index.retry.first) as usize')
    code=swap(code,'!self.outbox.is_empty()','self.index.output.first!=self.index.output.end')
    code=swap(code,'!self.removals.is_empty()','self.index.retry.first!=self.index.retry.end')
    a=code.index('                self.outbox')
    b=code.index('            }',a)
    code=code[:a]+"""                let f=host_facts(derived);
                let mut row=GaNotice::default();
                row.op=2;
                row.item.time=held.id.0;
                [row.item.x,row.item.y]=f.points;
                row.scale=f.scale;
                [row.top,row.right,row.bottom,row.left]=f.safe;
                self.queue(row);
"""+code[b:]
    code=code.replace('use std::collections::{BTreeSet, VecDeque};','').replace('use exact_game_session::Pad;','')
    code=re.sub(r'self\.(next|saves|posted|destroyed|stopped|dropped)\b',r'self.state.\1',code)
    a=code.index('            let Turn::Wait(next) = turn else {')
    b=code.index('            let audio_retry',a)
    return code[:a]+'''            let waiting=matches!(turn,Turn::Wait(_));
            let woken=waiting && !asked && self.woken.load(Ordering::SeqCst);
            match crate::k::ga_resume(matches!(turn,Turn::Ended),waiting,asked,woken).unwrap(){
                0=>continue,
                1=>{
                    if let Some(ctrl)=audio.as_deref_mut(){ctrl.stop();}
                    return Ok(());
                }
                _=>{}
            }
            let Turn::Wait(next)=turn else{unreachable!()};
'''+code[b:]

def product():
    path=src/'product.rs'
    code=path.read_text()
    for suffix,op in [('shaders',27),('assets',28)]:
        code=swap(code,'format!("{game}.'+suffix+'")',f'crate::save::leaf(game,{op},Default::default())')
    a=code.index('    let bundle = bundle(')
    b=code.index('    let supported =',a)
    code=code[:a]+'''    let launch_step=|done,kept,opening,ended|
        crate::k::ga_launch(done,game.hosted_with_assets.is_some(),kept,opening,ended).unwrap();
    let mut op=launch_step(0,false,false,false);
    let mut shaders=None;
    let mut assets=None;
    let (saves,mounted)=loop {
        match op {
            27=>shaders=Some(bundle(&boot,game.name)?),
            28=>assets=asset_bundle(&boot,game.name)?,
            1=>break AtomicSaveWriter::open_mount(&boot.files_dir,game.name)?,
            _=>unreachable!()
        }
        op=launch_step(op,false,false,false);
    };
    let bundle=shaders.unwrap();
'''+code[b:]
    code=swap(code,'''    if mounted.kept.is_some() {
        pump = pump.restoring();
    }''','''    op=launch_step(op,mounted.kept.is_some(),false,false);
    if op==2 {
        pump=pump.restoring();
        op=launch_step(op,false,false,false);
    }''')
    a=code.index('        pump.clear_wake();')
    b=code.index('    };',a)
    code=code[:a]+'''        assert_eq!(op,3);
        pump.clear_wake();
        let mut batch=frame.drain();
        let opening=pump.opening(&mut batch)?;
        let pumped=pump.take(batch)?;
        pumped.refuse_overflow()?;
        op=launch_step(op,false,opening.is_some(),pumped.ended);
        match op {
            5=>break opening.unwrap(),
            6=>return Ok(()),
            4=>pump.park(),
            _=>unreachable!()
        }
        op=launch_step(op,false,false,false);
'''+code[b:]
    path.write_text(code)

def keys(src):
    # Materialize the Rust constant from the committed K bytes.
    rows=[ast.literal_eval(line.split('=',1)[1]) for line in (root/'keys.lsrk').read_text().splitlines() if line.startswith('const ga_')]
    codes,names=rows
    table=''.join(f'    ({code}, "{names[i*12:i*12+12].decode().strip()}"),\n' for i,code in enumerate(codes))
    (src/'keys.rs').write_text('pub const KEY_TABLE:&[(i32,&str)]=&[\n'+table+'''];
pub fn android_keycode_to_physical(keycode:i32)->Option<&'static str>{
    let id=crate::k::ga_key(keycode).unwrap();
    id.checked_sub(1).map(|i|KEY_TABLE[i as usize].1)
}
''')
