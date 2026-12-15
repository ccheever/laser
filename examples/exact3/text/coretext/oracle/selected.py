"""Compile each unchanged window test with the Tier-2 links for its own plan."""
import json, os, re, subprocess, sys
from pathlib import Path

d=Path(os.environ['d'])
kind=sys.argv[1]
out=d/kind
out.mkdir(exist_ok=True)
libs={}
paths=set()
for row in (d/(kind+'.jsonl')).read_text().splitlines():
    obj=json.loads(row)
    if obj['reason']=='compiler-artifact':
        for f in obj['filenames']:
            paths.add(str(Path(f).parent))
            if f.endswith('.rlib'):
                libs[obj['target']['name']]=f
del libs['exact_apple_session']
apple=Path.cwd()/'apple'
os.environ['CARGO_MANIFEST_DIR']=str(apple)
def compile_rs(source,target,*args):
    cmd=['rustc','--edition=2021',str(source),'-o',str(target),*args]
    for path in sorted(paths):
        cmd+=['-L','dependency='+path]
    for name,path in libs.items():
        if name.startswith('exact_') or name in ('contract','serde_json'):
            cmd+=['--extern',name+'='+path]
    subprocess.run(cmd,check=True)
test=apple/'tests/window_abi_1212.rs'
cases=re.findall(r'#\[test\]\s+fn (\w+)\(',test.read_text())
assert len(cases)==2
(out/'sheet.contract').write_text(test.read_text().split('let src = r#"',1)[1].split('"#;',1)[0])
emit=out/'emit.rs'
emit.write_text('''
fn main(){
    let hello=contract::compile_path_mapped(std::path::Path::new("apps/hello/app.contract")).unwrap().0;
    let sheet=contract::compile(&std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap()).unwrap();
    for (idx,plan) in [hello,sheet].iter().enumerate(){
        let path=std::path::PathBuf::from(std::env::args().nth(2).unwrap()).join(format!("links{idx}.rs"));
        std::fs::write(path,exact_core_link::emit_tier2(plan).unwrap()).unwrap();
    }
}''')
compile_rs(emit,out/'emit')
subprocess.run([out/'emit',out/'sheet.contract',out],check=True)
status=0
cfg=['--cfg','exact_core_product','--cfg','exact_tier2_text','--cfg','feature="tier2-text"']
for idx,case in enumerate(cases):
    os.environ['EXACT_CORE_LINKS']=str(out/f'links{idx}.rs')
    lib=out/f'libapple{idx}.rlib'
    compile_rs(apple/'src/lib.rs',lib,'--crate-type=rlib','--crate-name','exact_apple_session',*cfg)
    binary=out/f'window_abi_1212-{idx}'
    compile_rs(test,binary,'--test','--extern','exact_apple_session='+str(lib),*cfg)
    result=subprocess.run([binary,'--exact',case])
    status=max(status,result.returncode)
sys.exit(status)
