"""Confirm that the host takes its snapshot results from live K calls."""
import re,subprocess,os

entries=['apple_snapshot_'+s for s in
         ('publish','cached','retain','accessible','copy_bytes','apply','children','extent','index','mask','modal','observe','ordinal','parent','place','presentation','walk')]

def instrument(work):
    src=work/'abi/shot.rs'
    lines=[]
    current=None
    seen=set()
    for line in src.read_text().splitlines():
        m=re.match(r'pub fn (\w+)\(.*-> Result<.*\{',line)
        if m and m[1] in entries:
            current=m[1]
            lines.append(line)
            lines.append(f'    if std::env::var("SHOT_SKIP").as_deref()==Ok("{current}") {{ return Ok(Default::default()); }}')
            continue
        if current and line.lstrip().startswith('Ok('):
            lines.append(f'    if std::env::var_os("SHOT_TRACE").is_some() {{ eprintln!("SHOT:{current}"); }}')
            assert line.strip()=='Ok(out_ret)' and current not in seen,current
            seen.add(current)
            # Perturb only a successful return. Keep the original side effects
            # and run the same hook with the bad answer discarded as a control.
            wrong='25' if current=='apple_snapshot_apply' else 'Default::default()'
            lines.extend([
                f'    if std::env::var("SHOT_ALTER").as_deref()==Ok("{current}") {{',
                f'        let altered={wrong};',
                f'        eprintln!("ALTER:{current}");',
                f'        return Ok(if std::env::var("SHOT_DISCARD").as_deref()==Ok("{current}") {{ out_ret }} else {{ altered }});',
                '    }'])
            current=None
        lines.append(line)
    assert seen==set(entries)
    src.write_text('\n'.join(lines)+'\n')

def check(binary,work,expected,record):
    def observe(skip='',alter='',discard=''):
        p=subprocess.run([binary],env=dict(os.environ,SHOT_TRACE='1',SHOT_SKIP=skip,
                         SHOT_ALTER=alter,SHOT_DISCARD=discard),cwd=work,capture_output=True,text=True)
        if alter: assert 'ALTER:'+alter in p.stderr,alter
        return p.returncode,p.stdout,re.findall(r'^SHOT:(\w+)$',p.stderr,re.M)
    code,data,calls=observe()
    assert not code and data==expected
    record['adapter_calls']={name:calls.count(name) for name in entries}
    record['bypass']={}
    record['result_controls']={}
    for name in entries:
        assert name in calls,name
        code,result,trace=observe(skip=name)
        assert name not in trace
        assert code or result!=data,name
        record['bypass'][name]='exit' if code else 'vectors'
        code,result,trace=observe(alter=name)
        assert code or result!=data,name
        assert observe(alter=name,discard=name)==(0,data,calls),name
        record['result_controls'][name]=dict(altered='exit' if code else 'vectors',discard='matched')
