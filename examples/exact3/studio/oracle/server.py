"""Compile the pinned binary twice, once as an oracle and once with K calls."""
from pathlib import Path
import os, re, json, subprocess

SKIPS = {
    'parse_content_length': 'Ok(42)', 'strip_http_crlf': 'Ok("stub")',
    'trim_http_ows': '"stub"', 'is_header_token': 'true', 'is_safe_segment': 'true',
    'allowed_host': 'true', 'allowed_origin': 'true', 'reason': 'String::new()',
    'decode': '"stub".into()',
}

def harness(crate, install, probe):
    src=crate/'server/src'
    ref=(src/'main.rs').read_text()
    body=Path('oracle/adapter/http.rs').read_text()
    assert re.findall(r'(?m)^pub fn (\w+)\(',body)==list(SKIPS)
    name='http_oracle' if probe else 'http_port'
    if probe:
        body+="""
fn skipped(name: &str) -> bool {
    static SKIP: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SKIP.get_or_init(|| std::env::var("STUDIO_HTTP_SKIP").unwrap_or_default()) == name
}
"""
        for fn,value in SKIPS.items():
            prefix=re.search(r'pub fn '+fn+r'\(.*?\{',body)[0]
            body=body.replace(prefix,prefix+f'\n    if skipped("{fn}") {{ return {value}; }}')
        ref+='\n'+Path('oracle/http.rs').read_text()
        wrapper='fn main(){original::compare();}'
    else:
        test=ref[ref.index('#[cfg(test)]\nmod tests'):]
        for fn in SKIPS:
            if fn.startswith('allowed_'):
                pattern=r'(?ms)^    fn '+fn+r'\(.*?^    }'
                replacement=f'    fn {fn}(&self, s: &str) -> bool {{ super::http::{fn}(self.port,s) }}'
            else:
                pattern=r'(?ms)^fn '+fn+r'\(.*?^}'
                replacement=f'use super::http::{fn};'
            ref,count=re.subn(pattern,replacement,ref)
            assert count==1,fn
        assert ref.endswith(test)
        wrapper=Path('oracle/paths.rs').read_text()+'\nfn main(){}'
    install(ref,src/(name+'.rs'))
    install(f'mod http {{\n{body}\n}}\n{wrapper}\n#[path="../src/{name}.rs"] mod original;\n',
            crate/'server/examples'/(name+'.rs'))

def probe(crate,abi,target,compiled,install,isolated,run,section):
    harness(crate,install,True)
    compiled('rustc','-p','exact-studio-server','--example','http_oracle','--','-Copt-level=3','-L',abi,'-lstatic=port')
    exe=target/'debug/examples/http_oracle'
    output=run(exe,extra=isolated())
    generated,fixed=map(int,re.search(r'Random (\d+) fixed (\d+)',output).groups())
    assert generated>=1000000 and fixed==output.count('pub fn test_http_')-1
    section['server']=dict(generated=generated,fixed=fixed,skip_refused=[])
    for name in SKIPS:
        env=dict(os.environ,**isolated(),STUDIO_HTTP_SKIP=name)
        p=subprocess.run([exe],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        assert p.returncode and 'assertion ' in p.stdout and 'failed' in p.stdout, (name,p.stdout[-500:])
        section['server']['skip_refused'].append(name)
        section['commands'].append('STUDIO_HTTP_SKIP='+name+' $CARGO_TARGET_DIR/debug/examples/http_oracle')
    return output

def integrated(crate,target,tmp,compiled,install,isolated,run,section):
    harness(crate,install,False)
    output=compiled('test','-p','exact-studio-server','--example','http_port','--no-run','--message-format=json')
    events=[json.loads(row) for row in output.splitlines() if row.startswith('{')]
    exe,=[e['executable'] for e in events if e.get('executable') and e['target']['name']=='http_port']
    log=tmp/'http.calls'
    short=target/'st'
    parent=short if len(os.fsencode(short))<=54 else Path('.')
    result=run(exe,'--test-threads=1',cwd=short,
               extra=dict(isolated(),STUDIO_HTTP_TRACE=str(log),TMPDIR=str(parent)))
    passed=re.findall(r'test (\S+) \.\.\. ok',result)
    assert passed==section['exact-studio-server']['cases'] and passed
    calls=[list(SKIPS)[i] for i in sorted(set(log.read_bytes()))]
    # None of the five original targets supplies a path parameter.
    assert set(calls)==set(SKIPS)-{'decode'},calls
    section['server_overlay']=dict(cases=passed,entered=calls,passed=len(passed))
