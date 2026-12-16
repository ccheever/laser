"""A separate trace of calls made while each private origin case runs."""
from pathlib import Path
import os, re, subprocess

def trace(work):
    result={}
    for mode in ('regular','hourly'):
        cmd=['cargo','test','--offline','--locked','-p','exact-session','--lib','--',
             '--test-threads=1','--nocapture','origin_tests::','origin::account_launch_tests::']
        if mode=='hourly': cmd.append('--ignored')
        log=work/('calls_'+mode+'.log')
        with log.open('w') as f:
            code=subprocess.call(cmd,cwd=work/'tree',env=dict(os.environ,SES_ORIGIN_AUDIT='1'),
                stdout=f,stderr=subprocess.STDOUT)
        current=None
        calls={}
        for line in log.read_text(errors='replace').splitlines():
            match=re.match(r'^test ((?:origin_tests|origin)::\S+) \.\.\. ',line)
            if match:
                current=match[1]
                calls[current]=set()
            if current: calls[current].update(re.findall(r'@call=(ses_origin_\w+)',line))
        result[mode]=dict(command=' '.join(cmd),exit=code,
            entries={name:sorted(items) for name,items in calls.items()})
        if code:
            result[mode]['output']=log.read_text(errors='replace')[-2800:].replace(str(work.parent.parent),'$SCRATCH')
    return result

def instrument(lib):
    path=lib/'lib.rs'
    s=path.read_text()
    def insert(match):
        return match[0]+f'''
    if std::env::var("SES_ORIGIN_DROP").as_deref()==Ok("{match[1]}") {{
        eprintln!("omitted {match[1]}");
        return Ok(Default::default());
    }}
    if std::env::var_os("SES_ORIGIN_AUDIT").is_some() {{ eprintln!("@call={match[1]}"); }}
'''
    path.write_text(re.sub(r'pub fn (ses_origin_\w+)\([^\n]*?\) -> Result<\w+, LaserError> \{',insert,s))
