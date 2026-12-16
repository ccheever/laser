"""Confirm that the host takes its snapshot results from live K calls."""
import re,subprocess,os

entries=['apple_snapshot_'+s for s in
         ('apply','install','entries','cached','cache','inert','children','extent','index','mask','modal','observe','paint','hit','offsets','document','ordinal','parent','place','presentation','walk')]

native=['apple_snapshot_'+s for s in ('title','visit','visit_reorders','finish','base','measure')]+['scene_sparse_update','scene_sparse_frame']

def instrument(work, selected=entries):
    src=work/'abi/shot.rs'
    lines=[]
    current=None
    for line in src.read_text().splitlines():
        m=re.match(r'pub fn (\w+)\(.*-> Result<.*\{',line)
        if m and m[1] in selected:
            current=m[1]
            lines.append(line)
            lines.append(f'    if std::env::var("SHOT_SKIP").as_deref()==Ok("{current}") {{ return Ok(Default::default()); }}')
            continue
        if current and line.lstrip().startswith('Ok('):
            lines.append(f'    if std::env::var_os("SHOT_TRACE").is_some() {{ eprintln!("SHOT:{current}"); }}')
            current=None
        lines.append(line)
    src.write_text('\n'.join(lines)+'\n')

def check(binary,work,expected,record,selected=entries):
    def observe(skip):
        p=subprocess.run([binary],env=dict(os.environ,SHOT_TRACE='1',SHOT_SKIP=skip),
                         cwd=work,capture_output=True,text=True)
        return p.returncode,p.stdout,re.findall(r'^SHOT:(\w+)$',p.stderr,re.M)
    code,data,calls=observe('')
    assert not code and data==expected
    record['adapter_calls']={name:calls.count(name) for name in selected}
    record['bypass']={}
    for name in selected:
        assert name in calls,name
        code,result,trace=observe(name)
        assert name not in trace
        assert code or result!=data or trace!=calls
        record['bypass'][name]='exit' if code else 'vectors' if result!=data else 'call trace'
