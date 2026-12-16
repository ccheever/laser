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
        'dependent':['-p','exact-apple-tool','--test','canvas_2d'],
        'inputs':['-p','exact-apple-inputs','--features','exact-apple-session/canvas-draw','--lib','canvas_wake_drains_queued_input'],
    }
    result={}
    for side in ['stock','adapted']:
        if side=='adapted': install(tree,work)
        for name,args in profiles.items():
            cmd=['cargo','test','--offline','--locked',*args]
            config=flags if name!='dependent' else ''
            p=subprocess.run(cmd,cwd=tree,env=dict(os.environ,RUSTFLAGS=config),text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            raw=p.stdout
            (work/(side+'-'+name+'.log')).write_text(raw)
            def names(s):
                return sorted(re.findall(r'^test (\S+) \.\.\. '+s,raw,re.M))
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

def validate(results):
    for name,pair in results.items():
        assert pair['stock']==pair['adapted'], name+' stock/adapted divergence'
    for name,count in [('focused',3),('dependent',2)]:
        assert results[name]['stock']['exit']==0 and len(results[name]['stock']['passed'])==count,name
