"""Generate a call-and-discard control for each K-backed entry.

Build a separate copy of stock Rust with a discarded binding call just
inside each original body, and a copy of the adapter with the same scope
but no added call. Select one entry per process. Both binaries must match
on the original inputs. Change one completed K reply within that entry.
The stock control must then fail the dependency test, the adapter pass.
"""
import os, re, shutil, subprocess
from pathlib import Path
import integration as it
from adapter.install import install

# name -> completed binding to challenge, fixture filter. The inventory
# comes from Rust declarations below. An unclassified addition is an error.
REGULAR='audit_image_entries'
EXTRA='audit_entry_paths'
WAKE='wake_keeps_its_order_after_companion_input'
rules={}
def cases(op,names,fixture=REGULAR):
    for name in names.split():
        assert name not in rules
        rules[name]=(op,fixture)

cases('aim_publication','exact_images_take exact_images_take_accessible exact_images_take_paired exact_images_take_accessible_paired')
cases('aim_release','exact_images_free')
cases('aim_finish_entry','exact_images_acknowledge exact_images_refuse acknowledge_dialogs')
cases('aim_size_start','exact_images_sizes',EXTRA)
cases('aim_turn','exact_images_run')
cases('aim_turn','run_shown',EXTRA)
cases('aim_scroll_step','scroll',EXTRA)
cases('aim_capture','exact_images_shown_identity')
cases('aim_input_step','exact_images_press exact_images_native')
cases('aim_input_step','exact_images_text',EXTRA)
cases('aim_presented','set_presented_dialogs')
cases('aim_flush','exact_images_wake',WAKE)
cases('aim_flush','deliver_alert',EXTRA)
cases('aim_drain','drain_input',EXTRA)
cases('aim_field_search','exact_images_clock_shown_field_edit_queued')
cases('aim_field_step','exact_images_clock_shown_submit exact_images_clock_shown_text_with_capture')
cases('aim_source_slot','exact_images_snapshot_source')
cases('store.scene','resident_image_session',EXTRA)
cases('store.scene','scene.new')
cases('store.take_step','scene.take_with_access scene.take_paired_with_access')
cases('store.take_step','scene.take',EXTRA)
cases('store.flight_step','scene.acknowledge scene.refuse scene.acknowledge_dialogs')
cases('store.has','scene.applied_size')
cases('aim_projection','scene.project_live',EXTRA)
cases('aim_batch','scene.sizes')
cases('aim_dispatch','scene.dispatch_shown',EXTRA)
cases('aim_scroll_target','scene.scroll_target',EXTRA)
cases('aim_build_step','main','build')
cases('aim_exports','exports','build')

# A well-typed call for the stock control. No host effects. The stock
# computation still sees its original arguments, closures and storage.
# The second column runs only after the generated binding status check.
ops={
 'aim_constructor':('0,0,true','0'),
 'aim_publication':('0','0'),
 'aim_release':('true','false'),
 'aim_finish_entry':('1,0,true','0'),
 'aim_size_start':('true,false,false,0','1'),
 'aim_turn':('0,false,true','0'),
 'aim_scroll_step':('7,7,0.,4.,0','0'),
 'aim_capture':('true,false','0'),
 'aim_input_step':('1,0,true','0'),
 'aim_presented':('true,0','0'),
 'aim_flush':('false,true,false,true','0'),
 'aim_drain':('1,0','false'),
 'aim_field_search':('false,0,1','0'),
 'aim_field_step':('1,0,true,true,0','0'),
 'aim_source_slot':('true','0'),
 'aim_projection':('true,true','0'),
 'aim_batch':('1,&[2]','0'),
 'aim_dispatch':('1,1,true,false,false,false,false,false,0','255'),
 'aim_scroll_target':('1,1,false,false,true,1,1,8','!out_ret'),
 'store.scene':('0,7','false'),
 'store.take_step':('0,0,0,false,0,0,0,false,false,false,false,false','255'),
 'store.flight_step':('0,0,0,1,7,1,1,false,false,0,&mut [0;3]','255'),
 'store.has':('0,0','true'),
 'aim_build_step':('0,true,&mut [0;64]','0'),
 'aim_exports':('b"",&mut [0;128]','0'),
}

# Two generated consumers live in apple/src, outside the coverage table.
# Both are edited by the adapter, so challenge those operations as well.
shared={
    'exact_revision_header':('apple_revision_header',REGULAR),
    'exact_revision_rows':('apple_revision_rows',REGULAR),
    'exact_revision_release':('apple_revision_release',REGULAR),
    'exact_snapshot_visit_reorders':('aim_reorder','image_snapshot_reorder_sync_cross_crate_abi_empty_and_populated'),
}
ops.update(apple_revision_header=('true','0'),apple_revision_rows=('0,1','0'),
           apple_revision_release=('true','0'),aim_reorder=('1,2,true,3,4','0'))

def inventory(root):
    revisions=re.findall(r'fn (exact_revision_\w+)\(', (root.parent/'src/revision.rs').read_text())
    assert set(revisions)=={n for n in shared if n.startswith('exact_revision_')}
    src=root/'src'
    entries=(src/'entries.rs').read_text().split('#[cfg(all(test,')[0]
    factories=re.findall(r'constructor!\((?:@entry )?(?:\$prefix|"[^"]+"),\s*(\w+),\s*"([^"]+)"',entries)
    assert len(factories)==len(set(name for name,_ in factories))==12
    names=re.findall(r'\bfn (\w+)\s*\(',entries)
    scene=(src/'scene_bridge.rs').read_text().split('impl CoreImageScene {',1)[1].split('\n}',1)[0]
    names+=['scene.'+name for name in re.findall(r'pub fn (\w+)',scene)
            if name!='set_presented_dialogs'] # Pure CoreEngine effect, no K implementation.
    names+=re.findall(r'pub (?:unsafe extern "C" )?fn (\w+)\(', (src/'lib.rs').read_text())
    names+=re.findall(r'\bfn (\w+)\(', (root/'build.rs').read_text())
    names+=re.findall(r'pub fn (\w+)\(', (root/'export.rs').read_text())
    assert len(names)==len(set(names)) and set(names)==set(rules),set(names)^set(rules)
    return {**rules,**shared,**{name:('aim_constructor',REGULAR) for name,_ in factories}}

def bindings(work,env,key):
    target=work/(key+'.rs')
    out=[]
    active=None
    hits=set()
    for line in Path(env[key]).read_text().splitlines(True):
        out.append(line)
        match=re.match(r'\s*pub fn (r#)?(\w+)\(',line)
        if match: active=('store.' if match[1] else '')+match[2]
        if active not in ops: continue
        if 'LaserError::from_status(st)?;' not in line and not (line.strip().startswith('status(') and '?;' in line): continue
        result=ops[active][1]
        edit=f'return Ok({result});' if active.startswith('store.') else f'out_ret={result};'
        out.append(f'if crate::r9::change("{active}"){{{edit}}}\n')
        hits.add(active)
        active=None
    target.write_text(''.join(out))
    return target,hits

def scope(path,names):
    s=path.read_text()
    for name in names:
        if name=='$name':
            label='stringify!($name)'
        else:
            label='"'+name+'"'
        start=s.index('impl CoreImageScene {') if name.startswith('scene.') else 0
        pos=s.index('fn '+name.split('.')[-1],start)
        index=s.index('{',pos)+1
        s=s[:index]+f'\nlet _entry_scope=crate::r9::enter({label});\n'+s[index:]
    path.write_text(s)

def harness(folder,selected,stock,build):
    s=Path('oracle/r9.rs').read_text()+'\nfn shadow(name:&str){match name{\n'
    if stock:
        for name,(op,fixture) in selected.items():
            if (fixture=='build')!=build: continue
            args=ops[op][0]
            pre=''
            call='crate::k::'+op
            if op.startswith('store.'):
                pre='let mut s=crate::r9_store::host::Session::new(1).unwrap();s.create(0).unwrap();'
                call='s.'+op[6:]
            s+=f'"{name}" => {{{pre}let _={call}({args}).unwrap();}},\n'
    (folder/'r9.rs').write_text(s+'_=>{} }}\n')

def decorate(root,selected,stock):
    src=root/'src'
    entry=src/'entries.rs'
    lib=src/'lib.rs'
    harness(src,selected,stock,False)
    scope(entry,['$name']+[name for name in rules if name not in
          ('main','exports','exact_images_snapshot_source','resident_image_session') and not name.startswith('scene.')])
    scope(lib,['exact_images_snapshot_source','resident_image_session'])
    scope(src/'scene_bridge.rs',[n for n in rules if n.startswith('scene.')])
    with lib.open('a') as f:
        f.write('\nmod r9;\nextern crate self as exact_apple_images;\n')
        f.write('#[path="../tests/gesture_reorder_abi.rs"] mod image_gesture;\n')
        if stock:
            f.write('mod k {include!(env!("AIM_ABI"));}\nmod r9_store {include!(env!("AIM_STORE"));}\n')
        f.write('impl Drop for ImageSession {fn drop(&mut self){if r9::active(){eprintln!("R9 dropped");}}}\n')
    text=entry.read_text().rstrip()
    assert text.endswith('}')
    live='g==Some(wanted)' if stock else 'crate::admission::live(g,wanted)'
    deliver='crate::captured::deliver_dialog_commands' if stock else 'crate::entry_host::deliver'
    helper=f'fn audit_live(g:Option<u32>,wanted:u32)->bool{{{live}}}\nuse {deliver} as audit_deliver;\n'
    entry.write_text(text[:-1]+helper+Path('oracle/entry_probe.rs').read_text()+
                     Path('oracle/r9_probe.rs').read_text()+'}\n')

def compile_controls(run,work,tree,entries):
    manifest=tree/'apple/images'
    _,flags,libs=it.artifacts(run,tree,True)
    abi,hits=bindings(work,os.environ,'AIM_ABI')
    store,other=bindings(work,os.environ,'AIM_STORE')
    assert (hits|other)==ops.keys(),ops.keys()-(hits|other)
    saved=os.environ.copy()
    try:
        os.environ.update(AIM_ABI=str(abi),AIM_STORE=str(store),CARGO_MANIFEST_DIR=str(manifest))
        for arm in ('stock','mixed'):
            stock=arm=='stock'
            folder=work/arm
            root=it.stage(tree,folder)
            origin=work.parent/('stock_out' if stock else 'adapter_out')
            out=folder/'adapter_out'
            shutil.copytree(origin,out)
            if not stock:
                install(root)
            scope(out/'snapshot.rs',['exact_snapshot_visit_reorders'])
            revision=out/'revision.rs'
            scope(revision,[n for n in shared if n.startswith('exact_revision_')])
            drop='drop(Box::from_raw(revision.cast::<Revision>()));'
            text=revision.read_text()
            assert text.count(drop)==1
            revision.write_text(text.replace(drop,drop+'if crate::r9::active(){eprintln!("R9 dropped");}'))
            decorate(root,entries,stock)
            os.environ['OUT_DIR']=str(out)
            run(*flags,'--test','--cfg','feature="reports"','--crate-name','exact_apple_images',
                '-L',work.parent,'-lstatic=images','-lstatic=store',*it.extern(libs,it.deps+' '+it.devdeps),
                root/'src/lib.rs','-o',folder/'test')
            harness(folder,entries,stock,True)
            for file,name in [('build.rs','main'),('export.rs','exports')]:
                source=manifest/file if stock else Path('oracle/adapter')/file
                target=folder/file
                shutil.copyfile(source,target)
                scope(target,[name])
            with (folder/'build.rs').open('a') as f:
                f.write('\nmod r9;\n\n')
                if stock: f.write('mod k {include!(env!("AIM_ABI"));}\n')
            run('rustc','--edition=2021',folder/'build.rs','-L',work.parent,'-lstatic=images','-o',folder/'generate')
    finally:
        os.environ.clear()
        os.environ.update(saved)

def exercise(work,manifest,arm,fixture,name='',op=''):
    folder=work/arm
    env=dict(os.environ,AIM_CASE=name,AIM_CHANGE=op)
    if fixture=='build':
        out=folder/'files'
        if out.exists(): shutil.rmtree(out)
        out.mkdir()
        env['OUT_DIR']=str(out)
        args=[folder/'generate']
    else:
        args=[folder/'test',fixture,'--nocapture','--test-threads=1']
    p=subprocess.run(args,cwd=manifest,capture_output=True,text=True,env=env,timeout=120)
    if name:
        assert 'R9 entry '+name+'\n' in p.stderr,(name,arm,'entry absent',p.stderr[-400:])
    if op:
        assert 'R9 changed '+op+'\n' in p.stderr,(name,arm,'no completed call',op,p.stderr[-500:])
    if p.returncode==86:
        assert op and 'R9 panic ' in p.stderr,(arm,name,p.stderr[-500:])
        return None
    assert p.returncode==0,(arm,name,p.returncode,p.stdout[-400:],p.stderr[-700:])
    if fixture=='build':
        return p.stdout,{f.name:f.read_bytes() for f in out.iterdir()}
    assert '1 passed' in p.stdout,(arm,name,p.stdout[-300:])
    return [line.split('OBS ',1)[1] for line in p.stdout.splitlines() if 'OBS ' in line],p.stderr.count('R9 dropped')

def verify(run,work,tree,output,commands):
    manifest=tree/'apple/images'
    entries=inventory(manifest)
    folder=work/'dependency'
    folder.mkdir()
    compile_controls(run,folder,tree,entries)
    report=['entry\toperation\tfixture\tstock_discard\tmixed_change']
    # Both arms execute the same real fixture. Each fault gets its own
    # process so transferred registries and sessions are never replayed.
    baselines={}
    for fixture in sorted({v[1] for v in entries.values()}):
        stock=exercise(folder,manifest,'stock',fixture)
        mixed=exercise(folder,manifest,'mixed',fixture)
        assert stock==mixed,(fixture,'ordinary answers differ',str(stock)[-350:],str(mixed)[-350:])
        if fixture==REGULAR: assert stock[0]==Path('oracle/entries.txt').read_text().splitlines()
        baselines[fixture]=stock
    failed=[]
    for name,(op,fixture) in sorted(entries.items()):
        print('Checking dependency',name,op,flush=True)
        commands.append(f'AIM_CASE={name} AIM_CHANGE={op} $BUILD/dependency/{{stock,mixed}}/'+
                        ('generate' if fixture=='build' else 'test '+fixture+' --nocapture --test-threads=1'))
        # Without the changed reply, activating a scope cannot affect
        # the answer. The destructor count is observed on the release paths.
        ordinary=baselines[fixture]
        if name in ('exact_images_free','exact_revision_release'):
            ordinary=exercise(folder,manifest,'stock',fixture,name)
            assert ordinary[1]>0 and ordinary==exercise(folder,manifest,'mixed',fixture,name)
        control=exercise(folder,manifest,'stock',fixture,name,op)
        altered=exercise(folder,manifest,'mixed',fixture,name,op)
        if control!=ordinary or altered==ordinary:
            failed.append((name,control==ordinary,altered!=ordinary))
            continue
        report.append('\t'.join([name,op,fixture,'refused','panic' if altered is None else 'answer']))
    assert not failed,failed
    assert len(report)-1==len(entries)
    (output/'entry-controls.tsv').write_text('\n'.join(report)+'\n')
    return dict(entries=len(entries),rust_returns_refused=len(report)-1,
                changed_answers=sum(r.endswith('answer') for r in report),
                rejected_protocol=sum(r.endswith('panic') for r in report))
