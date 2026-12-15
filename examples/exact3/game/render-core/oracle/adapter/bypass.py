"""Trace successful ABI calls, then suppress them independently in fresh test processes."""
from pathlib import Path
import os
import re
import subprocess

def instrument(work,binding):
    # Only the test rlib is instrumented. The K archive, benchmarks and
    # delivery rlib remain byte-identical to the compiler's output.
    def hooks(m):
        name=m[2]
        return m[1]+'''
    static MODE:std::sync::OnceLock<u8>=std::sync::OnceLock::new();
    let mode=*MODE.get_or_init(||match std::env::var("RC_CHECK_CALL").as_deref(){
        Ok("trace")=>1,Ok("NAME")=>2,_=>0
    });
    if mode==2 {
        eprintln!("BYPASSED NAME");
        return Err(LaserError::Fail(0x5243));
    }
'''.replace('NAME',name)+m[3]+'''
    if mode==1 {
        std::thread_local!(static SEEN:std::cell::Cell<bool>=const{std::cell::Cell::new(false)});
        if !SEEN.replace(true){eprintln!("ENTERED NAME");}
    }
'''.replace('NAME',name)
    path=work/'witness.rs'
    text,n=re.subn(r'^(pub fn ((?:rc_|gmsh_)\w+)\([^\n]+\{\n)((?:    [^\n]*\n)*?    LaserError::from_status\(st\)\?;\n)',hooks,
                   binding.read_text(),flags=re.M)
    assert n and n==len(re.findall(r'^pub fn (?:rc_|gmsh_)',text,re.M))
    path.write_text(text)
    return path

def check(work,overlay,log):
    witnesses={}
    observed=set()
    traces=[]
    # These are the original test binaries. No edits to the tests, even to
    # choose cases. Avoid a panic-expected witness for an early return.
    for filename in re.findall(r'Running (?:unittests src/lib.rs|tests/suite.rs|tests/screen_hud.rs) \((.*)\)',log):
        exe=Path(filename)
        if not exe.name.startswith(('exact_game_render_core-','suite-','screen_hud-')):continue
        cwd=overlay/'game'/('2d' if exe.name.startswith('screen_hud-') else 'render-core')
        def probe(tag,*args):
            p=subprocess.run([exe,*args,'--test-threads=1','--show-output'],cwd=cwd,
                env=dict(os.environ,RC_CHECK_CALL=tag),stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
            return p.returncode,p.stdout
        rc,trace=probe('trace')
        traces.append(trace)
        (work/'witness.log').write_text('\n'.join(traces))
        assert rc==0,trace[-1400:]
        passed=set(re.findall(r'^test ([\w:]+) \.\.\. ok$',trace,re.M))
        cases={}
        for case,body in re.findall(r'^---- ([\w:]+) stdout ----\n(.*?)(?=^---- |^successes:|\Z)',trace,re.M|re.S):
            if case not in passed:continue
            for entry in set(re.findall(r'ENTERED ((?:rc_|gmsh_)\w+)',body)):
                observed.add(entry)
                cases.setdefault(entry,[]).append(('ADAPTER:' in body,case))
        for name in sorted(cases):
            if name in witnesses:continue
            for _,case in sorted(cases[name]):
                rc,fault=probe(name,'--exact',case)
                if rc and 'BYPASSED '+name in fault and 'test result: FAILED' in fault:
                    witnesses[name]=case
                    (work/('skip-'+name+'.log')).write_text(fault)
                    break
    # Each code path below was once missed by an otherwise green suite.
    if (Path(__file__).parents[2]/'producer/oracle/prepare.py').is_file():
        assert 'rc_receipt_part' in witnesses and 'gmsh_limit' in witnesses, sorted(witnesses)
    expected=Path(__file__).with_name('required.tsv')
    if expected.exists():
        required={line.split()[0] for line in expected.read_text().splitlines()}
        assert not required-witnesses.keys(),sorted(required-witnesses.keys())
    assert observed and not observed-witnesses.keys(),sorted(observed-witnesses.keys())
    (work/'witness.tsv').write_text(''.join(f'{name}\t{case}\n' for name,case in sorted(witnesses.items())))
    print('Rejected early returns through',len(witnesses),'K entries',flush=True)
    return witnesses
