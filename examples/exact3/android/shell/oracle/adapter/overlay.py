"""Assemble an isolated Cargo workspace. No writes through symlinks to the pin."""
from pathlib import Path
import os, shutil, re, fcntl, sys
from . import thermal

def replace(text, start, end, body):
    lo = text.index(start)
    return text[:lo] + body + text[text.index(end,lo):]

def traced_bindings(work):
    # Record the first actual call of each generated binding per test process.
    # Constants compiled outside this crate are deliberately excluded.
    def mark(m):
        return m[0]+"""
    thread_local! { static FIRST: std::cell::Cell<bool> = const { std::cell::Cell::new(true) }; }
    if FIRST.with(|flag| flag.replace(false)) {
        use std::io::Write;
        let mut sink=crate::trace_file();
        sink
            .write_all(format!("{}\\tNAME\\n",std::thread::current().name().unwrap_or("-")).as_bytes()).unwrap();
    }
""".replace('NAME',m[1])
    bindings = (work/'abi/shell.rs').read_text()
    # Log only completed FFI calls, after returning through the status check.
    pattern = r'(?ms)^pub fn (ash_\w+)\([^\n]+\{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;'
    traced,n = re.subn(pattern, mark, bindings)
    assert n == len(re.findall(r'(?m)^pub fn ash_',bindings)) and n
    return traced+"""
fn trace_file()->&'static std::fs::File {
    static FILE:std::sync::OnceLock<std::fs::File>=std::sync::OnceLock::new();
    FILE.get_or_init(|| std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("ASH_CALLS").unwrap()).unwrap())
}
"""

def prepare(work,run):
    root = Path(os.environ['RUST_TREE']).resolve()
    dest = Path(os.environ['TMPDIR'])/'integration-tree'
    if dest.exists():
        if not (dest/'.ash-overlay').exists(): raise RuntimeError(dest)
        shutil.rmtree(dest)
    # Preserve workspace paths used by include_str!, JNI fixtures and Cargo.
    shutil.copytree(root,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    (dest/'.ash-overlay').touch()
    shell = dest/'android/shell'
    src = shell/'src'
    abi = shell/'ash'
    abi.mkdir()
    (abi/'Cargo.toml').write_text('[package]\nname="ash-shell-abi"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    (abi/'lib.rs').write_text(traced_bindings(work))
    shutil.copy(work/'libash.a',abi)
    (abi/'build.rs').write_text('''fn main() {
    println!("cargo:rustc-link-search=native={}", env!("CARGO_MANIFEST_DIR"));
    println!("cargo:rustc-link-lib=static=ash");
    println!("cargo:rerun-if-changed=libash.a");
}''')
    manifest = shell/'Cargo.toml'
    manifest.write_text(manifest.read_text().replace('[dependencies]', '[dependencies]\nash = { package = "ash-shell-abi", path = "ash" }'))
    lock = dest/'game/Cargo.lock'
    old = lock.read_text()
    i = old.index('dependencies = [',old.index('name = "exact-android-shell"'))+len('dependencies = [')
    lock.write_text(old[:i]+'\n "ash-shell-abi",'+old[i:]+'\n[[package]]\nname = "ash-shell-abi"\nversion = "0.1.0"\n')
    adapter = Path('oracle/adapter')
    shutil.copy(adapter/'clock.rs',src)
    view = src/'view.rs'
    data = replace(view.read_text(),'impl Insets {','#[derive(Clone, Copy, Debug, PartialEq)]','')
    view.write_text(data[:data.index('pub(crate) fn valid_extent')]+(adapter/'view.rs').read_text())
    post = src/'post.rs'
    data = post.read_text()
    before = data[:data.index('#[derive(Default)]')].replace('use std::collections::VecDeque;', '')
    statuses = data[data.index('/// Typed enqueue'):data.index('#[derive(Default)]\nstruct State')]
    post.write_text(before + statuses + (adapter/'post.rs').read_text() + data[data.index('#[cfg(test)]\nmod tests'):])
    patch_input(src,adapter)
    patch_moves(src,adapter)
    patch_lifecycle(src,adapter)
    patch_boundary(src,adapter,work,run)
    patch_crossing(src,adapter)
    thermal.patch(src,replace)
    path=src/'crossing/diagnostics.rs'
    data=replace(path.read_text(),'        match self {','    }\n}','''        let (thermal,bits)=match self {
            Self::WindowTimeout(n)=>(false,n),
            #[cfg(any(test,target_os="android"))]
            Self::ThermalUnregister(code)=>(true,code as u64)
        };
        let mut bytes=[0;80];
        let n=ash::ash_message(thermal,bits,&mut bytes).unwrap() as usize;
        String::from_utf8(bytes[..n].to_vec()).unwrap()
''')
    path.write_text(replace(data,'fn write_diagnostic(', 'fn open_nonblocking(', (adapter/'diagnostics.rs').read_text()))
    from . import activity
    activity.patch(src,adapter,replace)
    for path in (root/'android/shell').rglob('*.rs'):
        rel = path.relative_to(root/'android/shell')
        if 'tests' in rel.parts or path.name=='tests.rs' or rel==Path('src/lib.rs'):
            assert (shell/rel).read_bytes()==path.read_bytes()
    return dest/'game'

def require_calls(records,expected):
    missing=expected-{fn for _,fn in records}
    if missing:
        raise ValueError(sorted(missing))

def integrate(work, run):
    with (work.parent/'overlay.lock').open('a') as lock:
        fcntl.flock(lock,fcntl.LOCK_EX)
        return check_overlay(work,run)

def suite(game,work,run,name,label):
    trace=work/(name+'.'+label+'.calls')
    os.environ['ASH_CALLS']=str(trace)
    data=run('cargo','test','--offline','--locked','--no-fail-fast','-p',name,
             *(['--lib','--','thermal::tests::','--test-threads=1'] if label=='thermal' else ['--','--test-threads=2']),cwd=game)
    del os.environ['ASH_CALLS']
    (work/(name+'.'+label+'.log')).write_text(data)
    passed=sum(map(int,re.findall(r'test result: ok\. (\d+) passed',data)))
    cases=sorted(re.findall(r'(?m)^test (.+?) \.\.\. ok$',data))
    assert passed and len(cases)==passed,(name,len(cases),passed)
    rows=trace.read_text().splitlines() if trace.exists() else []
    return cases, [r.rsplit('\t',1) for r in rows]

def check_overlay(work,run):
    names=['exact-android-shell','exact-game-android']
    stock=Path(os.environ['RUST_TREE']).resolve()/'game'
    reference={name:suite(stock,work,run,name,'stock') for name in names}
    game=prepare(work,run)
    from streams import compare
    streams=compare(game.parent/'android/shell/src',work,run)
    counts, calls, controls, covered = {}, {}, {}, {}
    required=set(Path('oracle/required-calls.txt').read_text().split())
    if sys.platform.startswith('linux'):
        required.update({'ash_diagnostic','ash_message','ash_sink','ash_pipe_access','ash_proc_fd'})
    completed=[]
    test_groups={}
    for name in names:
        expected,negative=reference[name]
        actual,rows=suite(game,work,run,name,'mixed')
        assert expected==actual,(name,set(expected)^set(actual))
        counts[name]=len(actual)
        calls[name]=sorted(set(fn for _,fn in rows))
        named={case.split(' - should panic')[0] for case in actual}
        covered[name]=len({case for case,_ in rows}&named)
        completed.extend(rows)
        if name=='exact-android-shell':
            seen={case for case,_ in rows}
            for prefix in ['boundary::handlers::tests','boundary::handlers::tests::events',
                           'boundary::handlers::tests::holders','crossing::lifecycle::tests',
                           'crossing::tests','crossing::tests::release_order','view_reports::tests']:
                group={case for case in named if case.rpartition('::')[0]==prefix}
                assert group and group<=seen,(prefix,group-seen)
                test_groups[prefix]=len(group)
            source=(game.parent/'android/shell/tests/crossing.rs').read_text()
            top=set(re.findall(r'(?m)^fn (\w+)\(',source)) & named
            assert top and top<=seen,top-seen
            test_groups['tests/crossing.rs']=len(top)
            child='diagnostics::holder_with_piped_stderr'
            waits=sum(case==child and fn=='ash_wait' for case,fn in rows)
            parents={case for case in named if case.startswith('diagnostics::') and case!=child}
            assert parents and waits==len(parents),(parents,waits)
            test_groups['diagnostics child waits']=waits
        def passes(records):
            return {'ash_clock','ash_wall','ash_derive'} <= {fn for _,fn in records}
        assert passes(rows),name
        # The stock package supplies every correct answer while bypassing K.
        assert not passes(negative), 'accepted stock-only adapter for '+name
        controls[name]='stock bypass refused'
    # The public probe uses a separate executable. Do not allow its pad or
    # clock calls to mask missing calls in either Cargo package.
    required.remove('ash_union')  # separately required by public_contract
    require_calls(completed,required)
    src=game.parent/'android/shell/src'
    if sys.platform=='darwin':
        thermal.darwin_fixture(src)
    pinned=Path(os.environ['RUST_TREE'])/'android/shell/src/android/thermal/tests.rs'
    assert (src/'android/thermal/tests.rs').read_bytes()==pinned.read_bytes()
    extra,rows=suite(game,work,run,names[0],'thermal')
    assert set(extra)<={case for case,_ in rows}
    bindings=sorted({fn for _,fn in rows})
    specific={'ash_notice','ash_thermal_error','ash_failed_frame','ash_thermal','ash_unregister','ash_clock_request','ash_nanos','ash_startup','ash_park','ash_worker','ash_manager'}
    if sys.platform=='darwin':
        specific.add('ash_message')
    require_calls(rows,specific)
    test_groups['thermal::tests']=len(extra)
    fixture=dict(passed=len(extra),bindings=bindings,host=sys.platform,
                 extra_darwin_fixture=sys.platform=='darwin')
    return dict(streams=streams,test_groups=test_groups,thermal=fixture,passed=counts,runtime_calls=calls,stock_bypass=controls,
                required_bindings=len(required),named_threads_with_calls=covered,
                stock_test_names_identical=True)

def patch_input(src,adapter):
    path=src/'input.rs'
    s=path.read_text().replace('BTreeMap, ','')
    s=s.replace('[self.x_px / self.density, self.y_px / self.density]',
                '[self.x_px,self.y_px].map(|p|f32::from_bits(ash::ash_points(p.to_bits(),self.density.to_bits()).unwrap()))')
    s=replace(s,'/// A world coordinate','/// Whether `a`','')
    s=replace(s,'    let quantized =','#[derive(Clone, Copy, Debug, PartialEq, Eq)]',
              '    ash::ash_farther(anchor[0],anchor[1],a[0],a[1],b[0],b[1]).unwrap()\n}\n\n')
    s=replace(s,'#[derive(Clone, Debug, Default)]\npub struct PadReservations','#[derive(Clone, Default)]\npub(crate) struct Inputs',(adapter/'input.rs').read_text())
    s=replace(s,'        INPUT_CAPACITY\n            .saturating_sub','    /// Fits a move',
              '        ash::ash_spare(u32::try_from(self.len()).unwrap(),u32::try_from(self.held_pointers).unwrap(),u32::try_from(self.keys.len()).unwrap(),u32::try_from(self.pads.count()).unwrap()).unwrap() as usize\n    }\n')
    s=replace(s,'    // Reserve releases for held contacts','    fn spare(', '')
    s=s.replace('HashMap, ','').replace('Arc<HashMap<KeyContact, i32>>','Arc<Keys>')
    s=replace(s,'#[derive(Clone, Copy, Hash, PartialEq, Eq)]\nenum KeyContact','// Android\'s motion dispatcher',(adapter/'contacts.rs').read_text())
    s=replace(s,'        self.focused && self.keys.get','    fn post_key','''        ash::ash_held(&self.keys.0,sample.device,sample.scan_code,sample.code,self.focused).unwrap()
    }

''')
    s=replace(s,'        let contact = KeyContact::from(sample);','        self.push(Input::Key(sample));','''        let spare=u32::try_from(self.spare()).unwrap();
        match ash::ash_press(&mut Arc::make_mut(&mut self.keys).0,sample.device,sample.scan_code,sample.code,
                             sample.phase as u32,sample.repeat_count,spare).unwrap() {
            1|2=>{},
            3=>return Repeat,
            _=>return Refused,
        }
''')
    s=replace(s,'        sample.density.is_finite()', '    // What the move does',
              '        ash::ash_projectable(sample.x_px.to_bits(),sample.y_px.to_bits(),sample.density.to_bits()).unwrap()\n    }\n')
    path.write_text(s)

def patch_lifecycle(src,adapter):
    path=src/'crossing/lifecycle.rs'
    data=replace(path.read_text(),'struct Post {','#[cfg(test)]\nmod tests;',(adapter/'lifecycle.rs').read_text()+(adapter/'applied.rs').read_text())
    data=data.replace('self.words[1] != 0 || self.words[5] != 0','ash::ash_inbox_flags(&self.words[..],self.closed).unwrap()&1!=0')
    data=data.replace('self.closed || self.words[3] != 0','ash::ash_inbox_flags(&self.words[..],self.closed).unwrap()&2!=0')
    path.write_text(data.replace('StampedLifecycle, LIFECYCLE_CAPACITY};','StampedLifecycle};'))
    path=src/'crossing.rs'
    data=replace(path.read_text(),'    loss_waits: bool,','    #[cfg(any(target_os = "android", all(test, target_os = "linux")))]', '    delivery: ash::AshFrame,\n')
    data=replace(data,'            loss_waits: false,','            #[cfg(any(target_os = "android", all(test, target_os = "linux")))]','            delivery: Default::default(),\n')
    data=replace(data,'        let was_focused =','            self.lifecycle.push(stamp);','''        let tag=lifecycle::pack(stamp.edge).0;
        let transition=ash::ash_transition(&mut self.delivery,tag,accepted).unwrap();
        let mut effect=0;
        if transition!=0 {
            let focused=transition==2;
            let backlog=!self.deferred_focus.is_empty();
            let admitted=!backlog && Arc::make_mut(&mut self.inputs).focus(focused,input_ns,stamp.at_ns);
            effect=ash::ash_defer(backlog,admitted,focused,u32::try_from(self.inputs.len()).unwrap()).unwrap();
            if effect&1!=0 {
                debug_assert!(self.deferred_focus.len() < LIFECYCLE_CAPACITY);
                Arc::make_mut(&mut self.deferred_focus).push_back((focused,input_ns,stamp.at_ns));
            }
        }
        if ash::ash_delivery(&mut self.delivery,tag,accepted,effect,self.lifecycle.len() as u32).unwrap() {
''')
    # Unmodified release_order seeds clear the same state the real drain reads.
    data+='''
#[cfg(test)]
impl<W> std::ops::Deref for State<W> {
    type Target=ash::AshFrame;
    fn deref(&self)->&Self::Target { &self.delivery }
}
#[cfg(test)]
impl<W> std::ops::DerefMut for State<W> {
    fn deref_mut(&mut self)->&mut Self::Target { &mut self.delivery }
}
#[cfg(test)]
trait SeedCut { fn take(&mut self)->Option<usize>; }
#[cfg(test)]
impl SeedCut for u32 {
    fn take(&mut self)->Option<usize> {
        std::mem::take(self).checked_sub(1).map(|n|n as usize)
    }
}
'''
    path.write_text(data)
    path=src/'input.rs'
    data=replace(path.read_text(),'        if focused != self.focused {','            self.focused = focused;', '''        let effect=ash::ash_focus(self.focused,focused,u32::try_from(self.len()).unwrap()).unwrap();
        if effect==0 {return false}
        debug_assert!(effect!=4, "assertion failed: self.len() <= INPUT_CAPACITY");
        if effect!=1 {
''')
    path.write_text(data.replace('if self.len() == INPUT_CAPACITY {','if effect==3 {'))

def patch_boundary(src,adapter,work,run):
    os.environ['ASH_ABI']=str(work/'abi')
    run('rustc','--edition=2021',adapter/'constants.rs','-L',work,'-lstatic=ash','-o',work/'constants')
    table=run(work/'constants')
    path=src/'boundary.rs'
    path.write_text(replace(path.read_text(),'macro_rules! boundary {','pub(crate) mod handlers;',table))
    path=src/'android/events.rs'
    decoder=(adapter/'motion.rs').read_text()+(adapter/'events.rs').read_text()
    data=replace(path.read_text(),'macro_rules! decode_motion {','#[cfg(test)]\npub(crate) use',decoder)
    data=replace(data,'            NonNull::new(raw.cast_mut())','        }\n    }','''            let ptr=NonNull::new(raw.cast_mut());
            match ash::ash_event_object(false,ptr.is_some()).unwrap() {
                1=>Ok(Self(ptr.unwrap())),
                2=>Err(Error::NullPtr(source)),
                _=>unreachable!()
            }
''')
    data=data.replace('Ok(!device.l()?.is_null())','Ok(ash::ash_event_object(true,!device.l()?.is_null()).unwrap()==1)')
    path.write_text(data)
    path=src/'boundary/handlers.rs'
    data=path.read_text().replace('super::BOUNDARY_FINGERPRINT','ash::ash_fingerprint().unwrap()')
    data=data.replace('use std::collections::BTreeMap;', (adapter/'holders.rs').read_text())
    data=data.replace('BTreeMap<i64, Holder>', 'Holders').replace('BTreeMap::new()', 'Holders::default()')
    data=data.replace('open || !self.holders.is_empty()', 'ash::ash_retain(open,self.holders.len() as u64).unwrap()')
    data=replace(data,'        let refusal = match (u32::try_from(width)','        if let Some(refusal)', '''        let refusal=match ash::ash_change(width,height).unwrap() {
            0=>{holder.extent=[u32::try_from(width).unwrap(),u32::try_from(height).unwrap()];None}
            1=>Some(ExtentRefusal::Negative),
            2=>Some(ExtentRefusal::UnsupportedExtent),
            _=>unreachable!()
        };
''')
    data=replace(data,'        fn read_insets(', '        let [width_px, height_px]', '''        if !ash::ash_insets([status,navigation,caption,cutout].as_flattened()).unwrap() {
            return Err(InsetRefusal::Negative);
        }
        let read_insets=|s:[i32;4]|Ok::<_,InsetRefusal>(Insets(s.map(|x|u32::try_from(x).unwrap())));
''')
    data=replace(data,'                if facts.derive().is_none() {','                completed_holder = true;', '''                let valid=facts.derive().is_some();
                let published=valid && self.publish_facts(token,facts,at_ns);
                match ash::ash_publication(valid,published,!published && self.holders[&token].id.completed()).unwrap() {
                    0=>return Ok(()),
                    1=>{self.insets_observed=true;return Ok(())}
                    2=>{},
                    3=>return Err(InsetRefusal::Projection),
                    4=>{refused_projection=true;continue}
                    _=>unreachable!()
                }
''')
    from . import handlers
    path.write_text(handlers.patch(patch_motion(data),replace))

def patch_motion(data):
    data=replace(data,'    let phase = match action.kind {','            return input(MotionInput::Moves(','''    let request=ash::ash_motion(action.kind,action.flags).unwrap();
    let phase=match request {
        1|2=>Phase::Down,3=>Phase::Up,4=>Phase::Cancel,
        5=>{
''')
    data=data.replace('        3 => {\n            return input(MotionInput::Cancel', '        6 => {\n            return input(MotionInput::Cancel')
    data=replace(data,'    let fresh = action.kind == 0;', '    match pointers.nth(index)', '''    let fresh=request==1;
    let index=ash::ash_motion_index(action.kind,action.index as u64).unwrap() as usize;
''')
    return data


def patch_crossing(src,adapter):
    path=src/'crossing/windows.rs'
    data=path.read_text().split('struct Retired<W>')[0].replace('use std::collections::BTreeMap;','')
    path.write_text(data+(adapter/'windows.rs').read_text())
    path=src/'crossing.rs'
    data=path.read_text()
    data=replace(data,'        Arc::as_ptr(&self.crossing)','    }\n}', '''        ash::ash_order(Arc::as_ptr(&self.crossing) as usize as u64,self.sequence,
            Arc::as_ptr(&other.crossing) as usize as u64,other.sequence).unwrap().cmp(&0)
''')
    data=data.replace('bound: bound.min(WINDOW_WAIT_BOUND),','bound: Duration::from_nanos(ash::ash_wait_ns(bound.as_secs(),bound.subsec_nanos()).unwrap()),')
    data=replace(data,'            match post(Arc::make_mut','        })\n    }\n}', '''            let posted=post(Arc::make_mut(&mut state.inputs),state.windows.density);
            let effects=ash::ash_input_effect(posted as u32,lifecycle_pending).unwrap();
            if effects&2!=0 {Continue((effects&1!=0,effects&4!=0))} else {Break(effects&1!=0)}
''')
    data=replace(data,'                if let Some(revision) = read_revision {','                let (accepted, posted) = state.post_lifecycle', '''                match ash::ash_thermal_revision(read_revision.is_some(),read_revision.unwrap_or(0),
                    state.inbox.thermal_revision,state.inbox.thermal_callback.map(Lifecycle::Thermal)==Some(edge)).unwrap() {
                    0=>return Break((None,false)),1=>return Break((Some(true),false)),_=>{}
                }
''')
    data=replace(data,'        if !Arc::ptr_eq(&shared.identity, &id.crossing) {','            id.end.request(at_ns);','''        let local=Arc::ptr_eq(&shared.identity,&id.crossing);
        let request=ash::ash_wait(local,false,id.end.completed(),false,true,false).unwrap();
        if request==6 {return WaitOutcome::UnknownWindow}
        if request==1 {
''')
    data=data.replace('        while !self.completed() {','        while ash::ash_wait(true,true,self.completed(),false,true,false).unwrap()==2 {')
    data=data.replace('        if id.end.wait(deadline) {','        let on_time=id.end.wait(deadline);\n        if ash::ash_wait(true,true,true,true,on_time,false).unwrap()==3 {')
    data=data.replace('        if !id.end.timed_out.swap(true, Ordering::Relaxed) {','        let charged=id.end.timed_out.swap(true,Ordering::Relaxed);\n        if ash::ash_wait(true,true,false,true,false,charged).unwrap()==4 {')
    from . import frame
    data=data.replace('if matches!(edge, Lifecycle::Thermal(_)) {', 'if ash::ash_post_route(lifecycle::pack(edge).0,false,false).unwrap()==1 {')
    data=data.replace('if posted {\n                    Continue((accepted, true))', 'if ash::ash_post_route(lifecycle::pack(edge).0,true,posted).unwrap()==3 {\n                    Continue((accepted, true))')
    data=data.replace('if Arc::ptr_eq(&self.0.shared.identity, &id.crossing) {','if ash::ash_writable(Arc::ptr_eq(&self.0.shared.identity,&id.crossing),false,false).unwrap() {')
    data=data.replace('if density.is_finite() && density > 0.0 {','if ash::ash_density(density.to_bits()).unwrap() {')
    path.write_text(frame.patch(data,replace,adapter))
    path=src/'crossing/publication.rs'
    from . import publication
    path.write_text(publication.patch(path.read_text(),replace))

def patch_moves(src,adapter):
    path=src/'input.rs'
    s=replace(path.read_text(),'#[derive(Clone, Copy)]\nstruct PendingMove','/// Each queue books',(adapter/'moves.rs').read_text())
    s=replace(s,'        if !matches!(slot, Slot::First | Slot::Keep)', '    fn take_moves(','''        let fit=ash::ash_fit(slot as u32,u32::try_from(*spare).unwrap()).unwrap();
        #[cfg(test)]
        if self.move_seed==Some(MoveSeed::RefuseFullReturn) && *spare==0 && matches!(slot,Slot::Keep|Slot::First) {
            return None;
        }
        *spare-=(fit>>3) as usize;
        self::slot(fit&7)
    }
''')
    s=replace(s,'        if sample.at_ns < old.sample.at_ns','    fn record_move(','''        let kept=self.moves.read(id+POINTER_IDS);
        let a=kept.unwrap_or(old).points_f64();
        let b=sample.points_f64();
        slot(ash::ash_move_slot(sample.at_ns<old.at_ns,sample==old,kept.is_some(),
            ash::ash_excursion(&self.anchors,id as u32,a[0],a[1],b[0],b[1]).unwrap()).unwrap())
    }
''')
    s=replace(s,'            let bit = 1 << id;', '            if self.held_pointer(id).is_none()', '''            let next=ash::ash_new_pointer(seen,sample.id).unwrap();
            if next==0 {continue}
            seen=next;
''')
    s=replace(s,'        // Contacts that merge free','        Posted::Queued\n    }', '''        let mut codes=[0u32;POINTER_IDS];
        for (code,(_,_,action)) in codes.iter_mut().zip(&planned) { *code=*action as u32; }
        #[cfg(test)]
        let seed=match self.move_seed {
            Some(MoveSeed::RefuseFullReturn)=>1,Some(MoveSeed::NoMergeCredit)=>2,
            Some(MoveSeed::BatchOrder)=>3,None=>0
        };
        #[cfg(not(test))]
        let seed=0;
        if !ash::ash_plan(&mut codes[..planned.len()],u32::try_from(self.spare()).unwrap(),seed).unwrap() {
            return Posted::Refused
        }
        for ((id,sample,_),code) in planned.into_iter().zip(codes) {
            self.record_move(id,sample,slot(code).unwrap());
        }
''')
    s=s.replace('self.moves.slots[0][id]','self.moves.read(id)')
    s=s.replace('self.moves.link_slots','self.moves.links[2] as usize')
    s=replace(s,'        if !self.projectable(sample) {\n            let (Phase::Up', '                self.pointers[id] = Some(sample);', '''        let action=ash::ash_pointer(sample.phase as u32,held.is_some(),self.projectable(sample),canceled,u32::try_from(self.spare()).unwrap()).unwrap();
        if action==4 {
            sample=PointerSample{phase:sample.phase,at_ns:sample.at_ns,primary:false,..held.unwrap()};
        }
        match action {
            1=>{
''')
    s=s.replace('Phase::Up | Phase::Cancel if held.is_some() => {','2|4 => {').replace('Phase::Move if held.is_some() => {','3 => {').replace('_ if canceled => return CanceledPrevious,','5 => return CanceledPrevious,')
    from . import queue
    path.write_text(queue.patch(s,adapter,replace))
