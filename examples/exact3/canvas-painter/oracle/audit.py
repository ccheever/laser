"""Differentials against Rust and deliberately bypassed scratch adapters."""
import os, re, shutil
from pathlib import Path


def math(s,run,e):
    run("rustc","--edition=2024","-O","oracle/unicode.rs","-o",s/"unicode")
    generated=run(s/"unicode")
    assert generated==Path("tables/debug.lsrk").read_text(), "Unicode table differs"
    saved=os.environ.get('CARGO_ENCODED_RUSTFLAGS')
    try:
        os.environ['CARGO_ENCODED_RUSTFLAGS']='-Lnative='+str(s)
        manifest="oracle/math/Cargo.toml"
        e["math_reference"]=run("cargo","tree","--locked","--offline","--manifest-path",manifest,"-p","libm").strip()
        out=run("cargo","run","--locked","--offline","--release","--manifest-path",manifest)
    finally:
        if saved is None: os.environ.pop('CARGO_ENCODED_RUSTFLAGS',None)
        else: os.environ['CARGO_ENCODED_RUSTFLAGS']=saved
    stats={}
    for row in out.splitlines():
        name,*numbers=row.split()
        if name=='unicode':
            e['unicode_scalars']=int(numbers[0])
            continue
        total,libdiffs,diffs,ulp,classes=map(int,numbers)
        assert total>0 and libdiffs==0
        stats[name]=dict(inputs=total,libm_differences=libdiffs,std_differences=diffs,
                         max_ulp=ulp,std_nan_class_differences=classes)
    assert stats.keys()=={'sqrtf','sqrt','hypot','sinf','cosf','fmaf','rem_euclid'}
    assert e['unicode_scalars']>1_000_000
    e['math']=stats
    print(out,flush=True)


def probes(s,flags,run,e):
    run('python3','oracle/adapter/overlay.py')
    root=s/'integrated/canvas-painter/src'
    def build(name,src,oracle):
        lib=s/('lib'+name+'.rlib')
        run("rustc",*flags,"--crate-type=rlib","--crate-name",name,src/"lib.rs","-o",lib)
        run("rustc",*flags,"--extern",f"k_painter={lib}",f"oracle/{oracle}.rs","-o",s/oracle)
    build('k_painter',root,'generated')
    # Exercise the same extra recordings through the real Rust binding,
    # including the conic centre and overflow pixels from the audit.
    kflags=[f"exact_canvas_painter={s}/libk_painter.rlib"
            if str(flag).startswith("exact_canvas_painter=") else flag for flag in flags]
    run("rustc",*kflags,"oracle/scenes.rs","-o",s/"bound_scenes")
    trace=s/"bound.bin"
    trace.unlink(missing_ok=True)
    os.environ["CP_TRACE"]=str(trace)
    run(s/"bound_scenes")
    del os.environ["CP_TRACE"]
    assert trace.read_bytes()==Path("oracle/scenes.bin").read_bytes()
    e["bound_scene_bytes"]=trace.stat().st_size
    for probe in ('draw','roots','shaded','float','parameters','revisions'):
        run('rustc',*flags,'--extern',f"k_painter={s}/libk_painter.rlib",
            f'oracle/{probe}.rs','-o',s/probe)
    draws,error=run(s/'draw').strip().split(' ',1)
    e['draw_budget']=dict(draws=int(draws),refusal=error)
    roots=[line.split() for line in run(s/'roots').splitlines()]
    assert roots and all(a==b for a,b in roots)
    e['radial_root_bits']=[a for a,b in roots]
    print('draw budget',e['draw_budget'],'roots',e['radial_root_bits'],flush=True)
    stats={}
    for line in run(s/'shaded').splitlines():
        kind,*values=line.split()
        total,refused,painted,samples=map(int,values)
        assert 0<painted<=total-refused and samples>0
        stats[kind]=dict(inputs=total,refused=refused,shaded=painted,grid_samples=samples)
    assert stats.keys()=={'drawImage','pattern','linear','radial','conic'}
    assert sum(row['inputs'] for row in stats.values())>=1_000_000
    e['shader_cases']=dict(seed='9e3779b97f4a7c15',cases=stats)
    print('shaders',stats,flush=True)
    seed,*counts=run(s/'float').split()
    cases,slots,edges,calls,errors,commands,values,shaded,pixels=map(int,counts)
    assert cases>=1_000_000 and calls==2*cases and 0<errors<calls
    assert slots>0 and edges>=7 and values>=4*pixels>0 and commands>=shaded>0
    e['float_recordings']=dict(seed=seed,inputs=cases,operand_slots=slots,edges_per_slot=edges,
        callbacks=calls,refused=errors,commands=commands,values=values,shaded=shaded,pixels=pixels)
    print('float recordings',e['float_recordings'],flush=True)
    seed,*counts=run(s/'parameters').split()
    linear,radial,conic,missing,angles,colors,samples=map(int,counts)
    assert min(linear,radial,conic)>0 and linear+radial+conic==angles==colors>=1_000_000
    assert 0<missing<colors and 0<samples<=colors
    e['float_gradients']=dict(seed=seed,linear=linear,radial=radial,conic=conic,
        absent_offsets=missing,angle_and_dither_pairs=angles,colors=colors,samples=samples)
    print('float gradients',e['float_gradients'],flush=True)
    seed,*counts=run(s/'revisions').split()
    adds,removes,refused,reused,sampled=map(int,counts)
    assert min(adds,removes,refused,reused)>0 and sampled>reused and sampled+refused>=1_000_000
    e['revisions']=dict(seed=seed,added=adds,removed=removes,refused=refused,reused=reused,sampled=sampled)
    print('revisions',e['revisions'],flush=True)
    out=run(s/'generated')
    lists,bad_lists,callbacks,bad_callbacks,images,invalid=map(int,out.split())
    assert min(lists,callbacks,images)>=1_000_000
    assert 0<bad_lists<lists and 0<bad_callbacks<callbacks and 0<invalid<images
    e['generated']=dict(seed='bd272dc587ab4123',canvas_list=lists,list_refusals=bad_lists,
        translate=callbacks,callback_refusals=bad_callbacks,image_names=images,invalid_utf8=invalid)
    print('generated',e['generated'],flush=True)
    skip(s,root,run,e,build)


def skip(s,root,run,e,build):
    # Discover the outward API before adding instrumentation. Include the
    # public trait methods, both Shade implementations and the two commit
    # steps whose effects are visible only on subsequent calls.
    entries=[]
    for module in ('lib','translate','dashes','errors'):
        text=(root/(module+'.rs')).read_text()
        entries+=re.findall(r'\bpub fn (\w+)\(',text)
        entries+=re.findall(r'^\s*fn (from|fmt)\(',text,re.M)
    commands=(root/'commands.rs').read_text()
    entries+=[{'Bitmap':'sample_image','Gradient':'sample_gradient'}[ty]
              for ty in re.findall(r'impl Shade for (\w+)',commands)]
    entries+=['publish','collect']
    # The observer changes a successful K result only on the second call.
    # A wrapper that merely calls K and returns a Rust answer will then
    # agree with stock twice and fail the dependency assertion.
    effects={
        'new':'out_ret=1;', 'with_dashes':'h[3]=0;', 'size':'out_ret+=1;',
        'add_image':'out_ret=61;', 'translate':'out_ret=1;',
        'duplicate':'out_ret=false;', 'exhausted':'out_ret=1;',
        'display':'out_ret=0;', 'sample_image':'dst[3]=1;',
        'sample_gradient':'dst[3]=1;', 'publish':'out_ret=0;', 'collect':'h[0]+=1;',
    }
    aliases={'again':'duplicate','from':'exhausted','fmt':'display','canvas_list':'translate'}
    copy=s/'bypasses'
    shutil.copytree(root,copy,dirs_exist_ok=True)
    bindings=(s/'abi/engine.rs').read_text()
    for name,effect in effects.items():
        start=bindings.index(f'pub fn cp_{name}(')
        at=bindings.index('\n    Ok(',start)
        assert at<bindings.index('\n}',start)
        observer=f'''
    if crate::target()=="{name}" {{
        crate::CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if crate::CHANGE.load(std::sync::atomic::Ordering::Relaxed) {{ {effect} }}
    }}'''
        bindings=bindings[:at]+observer+bindings[at:]
    (copy/'observed.rs').write_text(bindings)
    def patch(module,old,new):
        p=copy/(module+'.rs')
        text=p.read_text()
        assert text.count(old)==1,(module,old)
        p.write_text(text.replace(old,new))
    patch('lib','include!(concat!(env!("S"),"/abi/engine.rs"))','include!("observed.rs")')
    with (copy/'lib.rs').open('a') as dest:
        dest.write('''
use std::sync::atomic::{AtomicBool,AtomicUsize};
pub static CHANGE: AtomicBool = AtomicBool::new(false);
pub static CALLS: AtomicUsize = AtomicUsize::new(0);
fn target() -> String { std::env::args().nth(2).unwrap() }
fn selected(mode: &str) -> bool { std::env::args().nth(3).as_deref()==Some(mode) }
''')
    with (copy/'translate.rs').open('a') as dest:
        dest.write('''
impl Context {
    pub fn store_probe(&self) -> (u64,u64,usize) {
        (self.h[0],self.h[22],self.h.len())
    }
}
''')
    # Keep the original early returns. The second fault per entry calls
    # K and substitutes the correct answer for this probe after the call.
    faults={
        'new':('translate','Err(CanvasError::Malformed(String::new()))',
               'if status != 0 {',''),
        'with_dashes':('translate','self','cp_with_dashes(&mut self.h).unwrap();','self.h[3]=1;'),
        'size':('translate','[self.h[1] as u32,self.h[2] as u32]',
                'let pair = cp_size(&self.h).unwrap();','return [4,2];'),
        'add_image':('translate','Err(CanvasError::Malformed(String::new()))',
                     'match status {','return Ok(());'),
        'translate':('translate','Ok(PaintList(vec![]))','let result = self.callback(lists);',
                     'return Ok(exact_canvas_painter::canvas_list(lists,[4,2]).unwrap());'),
        'canvas_list':('lib','Ok(exact_gpu_painter::PaintList(vec![]))',
                       'Context::new(size)?.translate(lists)',''),
        'again':('dashes','Ok(Self::default())','if !crate::k::cp_duplicate(&mut credit,&runs,dots).unwrap() {return Err(Exhausted)}',
                 'left.take(1)?; return Ok(Self{runs:self.runs.clone(),dots:self.dots.clone()});'),
        'from':('dashes','Self::Transitions','match crate::k::cp_exhausted().unwrap() {',''),
        'fmt':('errors','Ok(())','f.write_str(std::str::from_utf8(&bytes[..n as usize]).map_err(|_| std::fmt::Error)?)',
               'return std::fmt::Display::fmt(&exact_canvas_painter::CanvasError::Malformed("reason".to_owned()),f);'),
    }
    for name,(module,early,key,replacement) in faults.items():
        p=copy/(module+'.rs')
        text=p.read_text()
        start=text.index('{',text.index('fn '+name+'('))+1
        bypass=f'if crate::selected("skip_{name}") {{return {early};}}'
        p.write_text(text[:start]+bypass+text[start:])
        condition=f'crate::selected("replace_{name}")'
        restore=f'if {condition} {{ {replacement} }}'
        if name=='new':
            edit=f'let status=if {condition} {{0}} else {{status}}; '+key
        elif name=='canvas_list':
            edit=f'let result={key}; if {condition} {{Ok(exact_canvas_painter::canvas_list(lists,size).unwrap())}} else {{result}}'
        elif name=='from':
            edit=f'let value=crate::k::cp_exhausted().unwrap(); if {condition} {{return Self::Exhausted;}} match value {{'
        elif name=='again':
            edit=f'let ok=crate::k::cp_duplicate(&mut credit,&runs,dots).unwrap(); {restore} if !ok {{return Err(Exhausted)}}'
        elif name in ('fmt','add_image'):
            edit=restore+key
        else:
            edit=key+restore
        patch(module,key,edit)
    specials={
        'collect':('translate','assert_eq!(cp_collect(&mut self.h).unwrap(), 0);','self.h[0]=300;'),
        'sample_image':('commands','cp_sample_image(&self.q, &self.data, x, y, &mut dst).unwrap();','dst=[0;4];'),
        'sample_gradient':('commands','cp_sample_gradient(&q, &self.stops, x, y, dither, &mut dst).unwrap();','dst=[0;4];'),
    }
    for name,(module,call,correct) in specials.items():
        patch(module,call,f'if !crate::selected("skip_{name}") {{ {call} }} if crate::selected("replace_{name}") {{ {correct} }}')
    patch('commands','let mut p = cp_publish(h).unwrap() as usize;', '''
    let mut p = if crate::selected("skip_publish") { h[22] as usize } else { cp_publish(h).unwrap() as usize };
    if crate::selected("replace_publish") { p=h[22] as usize; }
''')
    assert len(entries)==len(set(entries)) and set(entries)==faults.keys()|specials.keys()|{'publish'}
    build('bypass',copy,'skip')
    e['adapter_entries']=entries
    e['bypass_rejected']=[]
    e['replacement_rejected']=[]
    for name in entries:
        args=[s/'skip',name,aliases.get(name,name)]
        out=run(*args)
        if name=='collect':
            counts=list(map(int,out.split()))
            assert len(counts)==5 and counts[0]==counts[1]>0 and counts[2]==counts[3]
            e['compaction']=dict(zip(('callbacks','calls','initial_words','live_words','loan_words'),counts))
            print('compaction',e['compaction'],flush=True)
        for mode,field in [('skip','bypass_rejected'),('replace','replacement_rejected')]:
            run(*args,mode+'_'+name,reject=True)
            e['runs'][-1]['expect_failure']=True
            e[field].append(name)
    print('adapter entries, skips refused, replacements refused',len(entries),
          len(e['bypass_rejected']),len(e['replacement_rejected']),flush=True)



def reference(s,r):
    """Use portable math for the answer stream. Run stock tests separately."""
    out=s/'reference'
    if not out.exists():
        shutil.copytree(r,out,ignore=shutil.ignore_patterns('.git','target'))
    def replace(file,changes):
        text=(r/file).read_text()
        for before,after in changes:
            assert text.count(before)==1,(file,before)
            text=text.replace(before,after)
        (out/file).write_text(text)
    replace('canvas-painter/Cargo.toml',[('[dependencies]', '[dependencies]\nlibm = "=0.2.16"')])
    lock=(r/'Cargo.lock').read_text()
    pos=lock.index('\n]',lock.index('dependencies = [',lock.index('name = "exact-canvas-painter"')))
    (out/'Cargo.lock').write_text(lock[:pos]+'\n "libm",'+lock[pos:])
    replace('canvas-painter/src/gradient.rs',[
        ('dx.hypot(dy)','libm::hypot(dx, dy)'),
        ('(dx * dx + dy * dy).sqrt()', 'libm::sqrtf(dx * dx + dy * dy)'),
        ('px.mul_add(u, py.mul_add(v, w))', 'libm::fmaf(px, u, libm::fmaf(py, v, w))'),
        ('(angle as f32).sin_cos()', 'libm::sincosf(angle as f32)'),
        ('(b * b - 4. * a * c).sqrt()', 'libm::sqrt(b * b - 4. * a * c)'),
    ])
    replace('canvas-painter/src/image.rs',[
        ('at[k].rem_euclid(size[k])',
         '{ let r = libm::fmod(at[k], size[k]); if r < 0. { r + size[k] } else { r } }'),
    ])
    # A prior observation run may have left hooks in this scratch file.
    shutil.copyfile(r/'canvas-painter/src/translate.rs',out/'canvas-painter/src/translate.rs')
    return out
