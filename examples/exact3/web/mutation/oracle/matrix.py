"""Supply frozen collaborator facts to the reference's private Rust functions."""
import json,os,shutil
from pathlib import Path

def prepare(work,item,run):
    src=Path(os.environ['RUST_TREE'])/'web/src'
    for f in src.glob('host-*.js'): shutil.copy(f,work)
    shutil.copy(src/'mutation.js',work)
    host=(src/'mutation_host.rs').read_text()
    code=host[host.index('const MEMBER_TARGET'):host.index('pub(super) fn mutation_sends')]
    code+=host[host.index('pub(super) fn host_runtime'):host.index('#[test]')]
    for name in ('host_reply','reply_recovery','inspector_sites','request_template','checkpoint'):
        code+=item('mutation_host',name)
    code+=item('mutation_gates','guard_gates')+item('mutation','route_turn')
    (work/'private.rs').write_text(code)
    (work/'siblings.rs').write_text('mod events {\n'+item('events','replace_once')+
         '}\nmod control_emission {\n'+item('control/emission','parts')+
         '}\nmod routes {\n'+item('routes','select_template')+item('routes','commit_call')+
         "pub struct InstanceSlots<'a>(pub &'a bool); impl InstanceSlots<'_> {pub fn keeps(&self)->bool{*self.0}}\n}\n")
    shutil.copy('oracle/matrix.rs',work)
    os.environ['BINDINGS']=str(work/'webmutation.rs')
    run('rustc','--edition=2021','-O',work/'matrix.rs','-L',work,'-lstatic=webmutation','-o',work/'matrix')
    rows=[]
    for line in run(work/'matrix','cases').splitlines():
        op,flags,text,status,want=line.split('\t')
        rows.append([op,[int(f) for f in flags.split(',')],[] if op=='host_emit' else [bytes.fromhex(text).decode()],
                     {status:bytes.fromhex(want).decode()},['frozen sibling inputs']])
    return rows

def compare(work,run):
    result=run(work/'matrix','generate')
    print(result,flush=True)
    return json.loads(result)

def requests(work,item,run):
    for filename,file,name in [('escape','sanitize','escape_inline_script'),('quote','resource','quote'),
                               ('request_reference','mutation','request')]:
        (work/(filename+'.rs')).write_text(item(file,name))
    shutil.copy('oracle/request.rs',work)
    os.environ['BINDINGS']=str(work/'webmutation.rs')
    run('rustc','--edition=2021','-O',work/'request.rs','-L',work,'-lstatic=webmutation',
        '@'+str(work/'serde_json.args'),'-o',work/'request')
    no_body,body,invalid=map(int,run(work/'request').split())
    assert no_body+body==1000000 and min(no_body,body)>0 and invalid==384
    return dict(seed='9b3e172b',no_body=no_body,body=body,invalid_utf8=invalid)
