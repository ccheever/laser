"""Link the unchanged engine and test dependencies built by cargo test."""
import json
from pathlib import Path
import re
import subprocess

def traces(stderr):
    return sorted(set(re.findall(r'CE_RETURN\[(\w+)\]',stderr)))

def harvest(tmp, cases, libs, paths):
    test=cases.read_text()
    literals=re.findall(r'r(#+)"(.*?)"\1', test, re.S)
    sources=[s for _,s in literals if 'component App' in s]
    assert len(sources)==7
    preamble=test[test.index("use exact_core_engine"):test.index("fn find_node")]
    lines=',\n'.join('r###"'+s+'"###' for s in sources)
    text=f'const SOURCES: [&str; {len(sources)}]=[{lines}];\n'
    text+=preamble.replace("fn host(","pub fn host(")
    ref=Path("oracle/reference.rs").read_text()
    ref=ref.replace('fn main() {','fn main() { loan_trace();')+"\n"+Path('oracle/loans.rs').read_text()
    fields=Path("oracle/adapter/fields.rs").read_text()
    ref=ref.replace('include!("adapter/fields.rs");',fields)
    src=tmp/"reference.rs"
    src.write_text(ref+"\nmod original {\n"+text+"}\nuse original::host;\n"+
                   Path("oracle/fixtures.rs").read_text().replace("in SOURCES","in original::SOURCES"))
    src.write_text(src.read_text().replace("const SOURCES:", "pub const SOURCES:"))
    names=['exact_core_engine','exact_plan','exact_route','exact_scene','exact_engine_api','exact_core_plan','contract']
    args=['rustc','--edition=2021','-Awarnings',src,'-o',tmp/'reference']
    for d in sorted(paths):
        args+=['-L',d]
    for name in names:
        args+=['--extern',name+'='+str(libs[name])]
    subprocess.run(args,check=True)
    (tmp/'link.json').write_text(json.dumps(list(map(str,args[6:]))))
    proc=subprocess.run([tmp/'reference'],capture_output=True,text=True,check=True)
    return proc.stdout,traces(proc.stderr)

def from_cargo(tmp, tree, cases):
    args=['cargo','test','--offline','--locked','-p','exact-core-engine','--test','multi_window_1212','--message-format=json','--','--nocapture']
    print(' '.join(args),flush=True)
    result=subprocess.run(args,cwd=tree,capture_output=True,text=True)
    print(result.stderr[-1400:],flush=True)
    libs={}
    paths=set()
    for line in result.stdout.splitlines():
        if not line.startswith('{'): continue
        msg=json.loads(line)
        if msg.get("reason")=="compiler-message" and msg["message"].get("level")=="error":
            print(msg["message"]["rendered"],flush=True)
        if msg.get("reason")=="build-script-executed" and msg.get("out_dir"):
            paths.add(Path(msg["out_dir"]))
        if msg.get('reason')!='compiler-artifact': continue
        for f in msg['filenames']:
            paths.add(Path(f).parent)
            if f.endswith('.rlib'): libs[msg['target']['name']]=Path(f)
    if result.returncode:
        print("\n".join(line for line in result.stdout.splitlines() if not line.startswith("{"))[-2500:])
        result.check_returncode()
    counts=re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',result.stdout)
    declared=len(re.findall(r'^#\[test\]',cases.read_text(),re.M))
    assert counts and declared>0 and counts.groups()==(str(declared),'0')
    values,markers=harvest(tmp,cases,libs,paths)
    return values,dict(command=' '.join(args),passed=int(counts[1]),calls=traces(result.stderr),
                       reference_calls=markers)
