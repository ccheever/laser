from pathlib import Path as P
import subprocess,os,shutil,json

def compare(work):
    rust=P(os.environ['RUST_TREE'])
    web=rust/'web/src'
    for file,start,dest in [('sanitize','pub fn escape_inline_script(','escape'),('resource','pub(crate) fn quote(','quote')]:
        text=(web/(file+'.rs')).read_text()
        i=text.index(start)
        (work/(dest+'.rs')).write_text(text[i:text.index('\n}',i)+2])
    (work/'hook_ref.rs').write_text(P('oracle/hooks.rs').read_text().split('fn hex(')[0])
    adapter=P('oracle/adapter/resource.rs').read_text()
    (work/'parts.rs').write_text(adapter[adapter.index('fn draft('):adapter.index('pub(crate) fn quote(')]+adapter[adapter.index('const PART:'):]+adapter[adapter.index('fn pack('):adapter.index('pub(crate) fn resource_failure')]+P('oracle/adapter/transport.rs').read_text())
    shutil.copyfile('oracle/strings.rs',work/'strings.rs')
    command=['cargo','build','--locked','--offline','-p','serde_json','--message-format=json']
    data=subprocess.check_output(command,cwd=rust,text=True,env=dict(os.environ,CARGO_PROFILE_DEV_DEBUG='0'))
    files=[P(f) for row in data.splitlines() for f in json.loads(row).get('filenames',[]) if f.endswith('.rlib')]
    lib,=[f for f in files if f.name=='libserde_json.rlib' or f.name.startswith('libserde_json-')]
    subprocess.run(['rustc','--edition=2021','-O','-Awarnings',work/'strings.rs','--extern','serde_json='+str(lib),
        *['-Ldependency='+str(d) for d in sorted({p.parent for p in files})],
        '-L',work,'-lstatic=resources','-o',work/'strings'],check=True)
    result=json.loads(subprocess.check_output([work/'strings'],text=True))
    result['dependency']=command
    return result
if __name__=='__main__': print(compare(P(os.environ['TMPDIR'])))
