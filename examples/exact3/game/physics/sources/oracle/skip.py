"""Inject a returned default at individual K call sites, after the real run."""
import os, re, subprocess
from pathlib import Path

def instrument(path):
    source=path.read_text()
    pattern=r'(?m)^pub fn (ps_\w+)\(.*\) -> Result<\w+, LaserError> \{'
    def inject(m):
        return m[0]+f'''
        static SKIP:std::sync::OnceLock<bool>=std::sync::OnceLock::new();
        if *SKIP.get_or_init(||std::env::var("PS_SKIP").as_deref()==Ok("{m[1]}")){{
            return Ok(Default::default())
        }}'''
    path.write_text(re.sub(pattern,inject,source))
    os.environ.pop('PS_SKIP',None)

def challenges(game,log,evidence):
    # Execute Cargo's actual test binaries. Check that the same cases pass
    # without the fault. Neither a compile error nor a crash counts.
    paths=re.findall(r'^\s+Running .*?source_ground.rs \((.*)\)$',log.read_text(),re.M)
    assert paths, 'missing source_ground test executables'
    evidence['skip']={}
    def execute(path,entry):
        return subprocess.run([path,'--test-threads=1'],cwd=game,env=dict(os.environ,PS_SKIP=entry),
                 stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=120)
    for path in paths:
        p=execute(path,'')
        assert p.returncode==0 and 'test result: ok.' in p.stdout
    for entry in ('ps_handle','ps_tag','ps_failure','ps_open','ps_answer','ps_settle','ps_install','ps_tick','ps_register','ps_empty','ps_ends','ps_persistent','ps_depth','ps_ground'):
        for path in reversed(paths):
            p=execute(path,entry)
            failures=re.findall(r'^test (.+?) \.\.\. FAILED',p.stdout,re.M)
            if p.returncode==101 and failures:
                evidence['skip'][entry]=dict(binary=Path(path).name,exit=p.returncode,failed=failures)
                break
        assert entry in evidence['skip'], 'undetected skip '+entry
