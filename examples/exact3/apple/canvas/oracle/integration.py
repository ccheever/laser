"""Compile the untouched test modules against stock and adapted entry points."""
import os, re, subprocess
from pathlib import Path
import unit

def install(tree, work):
    apple=tree/'apple'
    for library in (apple,apple/'tool'):
        with (library/'src/lib.rs').open('a') as f:
            f.write(f'\n#[allow(dead_code,unused_imports)] #[path="{work}/abi/unit.rs"] mod k_canvas;\n')
        (library/'build.rs').write_text('fn main(){println!("cargo:rustc-link-search=native='+str(work)+'");println!("cargo:rustc-link-lib=static=apple_canvas");}\n')
    recorded=apple/'tool/src/recorded_canvas.rs'
    recorded.write_text(recorded.read_text().replace('use exact_canvas::list::{Op, Record};','use exact_canvas::list::Op; use replay::Record;'))
    h=apple/'tool/src/build/canvas.rs'
    h.write_text(h.read_text().replace('for op in crate::recorded_canvas::replay::REPLAY {',
        '''for number in 0.. {
        let Some(op) = exact_canvas::list::Op::from_code(crate::k_canvas::apple_canvas_supported(number).unwrap()) else {break};
        let op=&op;'''))
    unit.install(apple)

def suite(src,tree,work,flags):
    profiles={
        'lib': ['-p','exact-apple-session','--features','canvas-draw','--lib'],
        'focused':['-p','exact-apple-session','--features','canvas-draw','--lib','--','canvas::session_inputs_tests','min_content_shapes_each_word_once'],
        'default':['-p','exact-apple-session','--lib'],
        'dependent':['-p','exact-apple-tool','--test','canvas_2d'],
        'inputs':['-p','exact-apple-inputs','--features','exact-apple-session/canvas-draw','--lib','canvas_wake_drains_queued_input'],
    }
    result={}
    for side in ['stock','adapted']:
        if side=='adapted':
            install(tree,work)
            controls(tree,work,flags)
        for name,args in profiles.items():
            cmd=['cargo','test','--offline','--locked',*args]
            config=flags if name not in ('dependent','default') else ''
            p=subprocess.run(cmd,cwd=tree,env=dict(os.environ,RUSTFLAGS=config),text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            raw=p.stdout
            (work/(side+'-'+name+'.log')).write_text(raw)
            def names(s):
                return sorted(re.findall(r'^test (\S+)(?: - should panic)? \.\.\. '+s,raw,re.M))
            data=dict(command=' '.join(cmd),flags=config,exit=p.returncode,passed=names('ok'),
                      failed=names('FAILED'),ignored=names('ignored'),
                      errors=sorted(set(re.findall(r'^error\[.*',raw,re.M))))
            if p.returncode:
                data['diagnostics']=sorted(set(re.findall(r'^(?:called .*|a canvas is refused.*|.*expected .*found .*)$',raw,re.M)))[:15]
            result.setdefault(name,{})[side]=data
            print(side,name,len(data['passed']),len(data['failed']),data['errors'][:2],flush=True)
            if p.returncode and not data['failed']:print(raw[-750:],flush=True)
        for f in ['apple/canvas/min_content_tests.rs','apple/canvas/session_inputs_tests.rs','apple/tool/tests/canvas_2d.rs','apple/inputs/tests.rs']:
            assert (tree/f).read_bytes()==(src/f).read_bytes()
    return result

def validate(results,apple):
    for name,pair in results.items():
        assert pair['stock']==pair['adapted'], name+' stock/adapted divergence'
    # apple/src/lib.rs includes this module only on Apple targets.
    settings='settings::tests::settings_read_only_the_current_app_and_keep_the_last_bounded_value'
    for name in ('default','lib'):
        assert (settings in results[name]['stock']['passed'])==apple,name
    for name,count in [('focused',3),('dependent',3),('default',41+int(apple))]:
        assert results[name]['stock']['exit']==0 and len(results[name]['stock']['passed'])==count,name

    # A matching build failure must never stand in for a test run.
    lib=results['lib']['stock']
    assert len(lib['passed'])+len(lib['failed'])==40+int(apple) and not lib['errors']
    if lib['exit']:
        assert len(lib['failed'])==24 and len(lib['diagnostics'])==2
    inputs=results['inputs']['stock']
    if inputs['exit']:
        assert {e.split(':',1)[0] for e in inputs['errors']}=={'error[E0308]','error[E0425]'}
    else:
        assert len(inputs['passed'])==1

def controls(tree,work,flags):
    # Install these omissions only in the standalone disposable comparison.
    # Never put them in the Apple library or the aggregate adapter.
    replacements=[
        ('commands','pub fn records(bytes:&[u8]) -> Result<Vec<Record<\'_>>,String> {','return Ok(Vec::new());'),
        ('min_content','    let mode=match request.paragraph.white_space {','return 0.;'),
        ('post','                match crate::k_canvas::apple_canvas_post(code).unwrap(){','return true;'),
        ('field','    let key=k::apple_canvas_field_edit_queued(node,generation).unwrap();','return false;'),
        ('session','        let action = crate::k_canvas::apple_canvas_run_native(code).unwrap();','return true;')]
    for name,marker,body in replacements:
        source='session' if name in ('post','field') else name
        path=tree/'apple/canvas'/(source+'.rs')
        raw=path.read_text()
        assert raw.count(marker)==1
        guard='if std::env::var_os("CANVAS_SKIP_'+name+'").is_some() {'+body+'}'
        replacement=marker+guard if name=='commands' else guard+'\n'+marker
        path.write_text(raw.replace(marker,replacement))

def omissions(tree,work,flags):
    checks={}
    for name,tests in [('commands',2),('min_content',1),('session',2),('post',2),('field',2)]:
        tool=name=='commands'
        args=['-p','exact-apple-tool','--test','canvas_2d'] if tool else [
            '-p','exact-apple-session','--features','canvas-draw','--lib',
            'canvas::session_inputs_tests' if name!='min_content' else 'min_content_shapes_each_word_once']
        cmd=['cargo','test','--offline','--locked',*args]
        skip='CANVAS_SKIP_'+name
        env=dict(os.environ,RUSTFLAGS='' if tool else flags)
        env[skip]='1'
        p=subprocess.run(cmd,cwd=tree,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        (work/('skip-'+name+'.log')).write_text(p.stdout)
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
        assert p.returncode and len(failed)==tests,(name,p.returncode,failed,p.stdout[-600:])
        checks[name]=dict(command=skip+'=1 '+' '.join(cmd),exit=p.returncode,failed=sorted(failed))
    return checks
