"""Return zero before each K call in a separate test build of the adapter."""
import os
import shutil
from pathlib import Path
import re
import subprocess

root=Path(os.environ["D"])
copy=root/"skipped"
(copy/"k").mkdir(exist_ok=True,parents=True)
for name in ['mw.rs','mx.rs','pg.rs']:
    shutil.copy(root/'k'/name,copy/'k'/name)
source=(root/"k/md.rs").read_text()
names={"request","video","range","caret","empty"}
for name in names:
    source,n=re.subn(rf"^pub fn md_{name}\(.*\) -> Result<.*> \{{",lambda m:m[0]+"\n    return Ok(0);",source,flags=re.M)
    if n!=1:raise ValueError(name)
(copy/"k/md.rs").write_text(source)
subprocess.run(["rustc","--edition","2021","-Awarnings","--crate-type","rlib","--crate-name","port",
                Path(os.environ['OVERLAY'])/"markdown/src/lib.rs","-L",f"native={root}/k","-lstatic=md","-o",copy/"libport.rlib"],
               env=dict(os.environ,D=str(copy)),check=True)
for path,expected in [(root,"ok"),(copy,"FAILED")]:
    subprocess.run(["rustc","--edition","2021","--test","oracle/bypass.rs",
                    "--extern","stock="+(root/"rlib").read_text(),
                    "--extern","port="+str(path/"libport.rlib"),"-L",f"native={root}/k","-o",path/"probe"],check=True)
    result=subprocess.run([path/"probe","--test-threads=1"],stdout=subprocess.PIPE,text=True)
    if (result.returncode==0)!=(path==root) or set(re.findall(rf"^test (\w+) \.\.\. {expected}$",result.stdout,re.M))!=names:
        raise SystemExit(result.stdout)
print("refused",len(names),"adapter bypasses against stock Rust")

# Enumerate the public adapter, including duplicate names in separate scopes.
# The test order deliberately matches declaration order, independent of tags.
lib=(Path(os.environ['OVERLAY'])/'markdown/src/lib.rs').read_text()
checks=Path("oracle/visits.rs").read_text()
entries=list(re.finditer(r'^([ ]*)pub fn (\w+)\([^\n]*\{',lib,re.M))
tested=re.findall(r'visit!\(\d+,\s*(?:\{\s*)?(?:[\w.:]+[.:])?(\w+)\(',checks)
inventory=[m[2] for m in entries]
if tested!=inventory or not tested:
    raise ValueError((inventory,tested))
binding=(root/"k/md.rs").read_text()
# Substitute a different well-formed request for one operation at a time.
# For direct values, change the returned tag, pair or payload after success.
before='''
    let alter=crate::change(op);
    let (op,a,b,s,arg,kinds) = if alter {
        match op {
            12 => (op,a,b,s,arg,br#"[{"name":"file","link":"relative"}]"#.as_slice()),
            4 => (op,a,b,b"https://youtu.be/dQw4w9WgXcQ".as_slice(),arg,kinds),
            8 | 15 => (op,2,3,b"**z**".as_slice(),arg,kinds),
            21 => (22,a,b,s,arg,kinds),
            9 => (op,a,b,s,b"6:italic".as_slice(),kinds),
            20 => (op,a,b,s,b"1:z0:".as_slice(),kinds),
            39 => (op,2,b,s,arg,kinds),
            18 => (op,a,b,s,arg,kinds),
            _ => (op,a,b,b"z".as_slice(),arg,kinds),
        }
    } else { (op,a,b,s,arg,kinds) };
'''
binding,n=re.subn(r'^pub fn md_request\(.*\{',lambda m:m[0]+'\n    let original=op;\n'+before,binding,flags=re.M)
if n!=1:raise ValueError('missing request')
for name,tag in dict(request="original",argument=17,json_part=11,video=0,range=40,caret=41,empty=42).items():
    pattern=rf"(^pub fn md_{name}\(.*?LaserError::from_status\(st\)\?;)"
    record=f'crate::VISITS.with(|v| v.borrow_mut().push({tag}));'
    if name=='request':
        record+='''
    if alter && out_ret==0 && op==18 {
        let (from,to)=(53,52);
        let (start,end)=(w[2] as usize,w[0] as usize);
        *w[start..end].iter_mut().find(|v| **v==from).unwrap()=to;
    }'''
    else:
        edit='dst[1]=122;' if name=='json_part' else 'out_ret ^= 1;'
        record+=f' if crate::change({tag}) {{ {edit} }}'
    binding,n=re.subn(pattern,lambda m:m[0]+'\n    '+record,binding,flags=re.S|re.M)
    if n!=1:raise ValueError(name)

test=root/'visits'
(test/'k').mkdir(parents=True,exist_ok=True)
for name in ['mw.rs','mx.rs','pg.rs']:
    shutil.copy(root/'k'/name,test/'k'/name)
(test/'k/md.rs').write_text(binding)
def build(body):
    (test/'lib.rs').write_text(body+'\n'+Path('oracle/controls.rs').read_text())
    subprocess.run(['rustc','--edition','2021','-Awarnings','--crate-type','rlib','--crate-name','port',
                    test/'lib.rs','-o',test/'libport.rlib','-L',f'native={root}/k','-lstatic=md'],
                   env=dict(os.environ,D=str(test)),check=True)
    subprocess.run(['rustc','--edition','2021','oracle/visits.rs','--extern','stock='+(root/'rlib').read_text(),
                    '--extern','port='+str(test/'libport.rlib'),'-L',f'native={root}/k','-o',test/'probe'],check=True)

def probe(mode,refusal=None):
    p=subprocess.run([test/'probe',mode],capture_output=True,text=True)
    if (not refusal and p.returncode) or (refusal and (not p.returncode or refusal not in p.stderr)):
        raise SystemExit(f'expected {refusal or "success"} in {mode}: {p.stderr}')
    return p.stdout.splitlines()

build(lib)
answers=probe('stock')
probe('match')
probe('change')
print('matched',len(entries),'public functions to completed K calls and changed results',flush=True)

# Reify the stock fixture's Rust Debug value as a typed Rust literal. Check
# that the override really gives the same answer *before* testing dependence.
def literal(name,value):
    if name=='json_string':return '*dst='+value+'.into(); return;'
    if name=='face':value=value.replace('Some(AtomFace','Some(&*Box::leak(Box::new(AtomFace')+'))'
    if name in ('parse','spoken') and value.startswith('Atoms'):
        value=value.replace('faces: {}','faces: BTreeMap::new()')
    if name!='name':
        if value.startswith('"'): value+='.into()'
        else:
            value=re.sub(r'"[^"]*"',lambda m:m[0]+'.into()',value)
            value=value.replace('[','vec![').replace('Text(','Segment::Text(')
            value=value.replace('kind: Body','kind: ParagraphKind::Body').replace('role: Ink','role: Role::Ink').replace('(Bold)','(Command::Bold)')
    return 'return '+value+';'

if len(answers)!=len(entries):raise ValueError('incomplete stock outputs')
refused=0
for i,(m,value) in enumerate(zip(entries,answers),1):
    end=lib.index('\n'+m[1]+'}',m.end())
    # Keep the real forwarding body (including its K call) as a decoy.
    # Select only the measured invocation, not its use preparing arguments.
    body=lib[:m.end()]+'\nlet answer=(|| {'+lib[m.end():end]+'})();\n'
    body+=f'if crate::ENTRY.get()=={i} {{ '+literal(m[2],value)+' }\nanswer'+lib[end:]
    build(body)
    probe('match')
    probe('change',f'ignored {i} ')
    refused+=1
print('refused',refused,'of',len(entries),'stock answers after completed K calls',flush=True)

stock=(Path(os.environ['R'])/'markdown/src/wire.rs').read_text()
seed=re.search(r'^pub fn json_string\(.*?^\}',stock,re.M|re.S)[0]
mutant,n=re.subn(r'^    pub fn json_string\(.*?^    \}',lambda m:seed,lib,flags=re.M|re.S)
if n!=1: raise ValueError('missing json_string')
build(mutant)
probe('match','missed '+str(inventory.index('json_string')+1)+' ')
print('refused stock wire::json_string after matching its output')
markers=', '.join(repr(c) for c in '*_`~[]<>!#\\|-+>:/\r\n0123456789')
for name,early,why in [
        ('reply_runs','if s.len()>2048 {return None;}','missed reply_runs 2049'),
        ('plain','if !s.contains(['+markers+']) {return s.to_owned();}',f'missed {inventory.index("plain")+1} ')]:
    pos=entries[inventory.index(name)].end()
    build(lib[:pos]+early+lib[pos:])
    probe('match',why)
    print('refused partial bypass',name)
