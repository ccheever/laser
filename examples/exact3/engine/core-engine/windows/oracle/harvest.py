"""Link the unchanged engine and test dependencies built by cargo test."""
import json
import os
from pathlib import Path
import re
import subprocess

def harvest(tmp, cases, libs):
    test=cases.read_text()
    literals=re.findall(r'r(#+)"(.*?)"\1', test, re.S)
    sources=[s for _,s in literals if 'component App' in s]
    assert len(sources)==7
    preamble=test[test.index("use exact_core_engine"):test.index("fn find_node")]
    lines=',\n'.join('r###"'+s+'"###' for s in sources)
    text=f'const SOURCES: [&str; {len(sources)}]=[{lines}];\n'
    text+=preamble.replace("fn host(","pub fn host(")
    ref=Path("oracle/reference.rs").read_text()
    fields=Path("oracle/adapter/fields.rs").read_text()
    ref=ref.replace('include!("adapter/fields.rs");',fields)
    src=tmp/"reference.rs"
    src.write_text(ref+"\nmod original {\n"+text+"}\nuse original::host;\n"+
                   Path("oracle/fixtures.rs").read_text().replace("in SOURCES","in original::SOURCES"))
    src.write_text(src.read_text().replace("const SOURCES:", "pub const SOURCES:"))
    paths={p.parent for p in libs.values()}
    paths.update((Path(os.environ["CARGO_TARGET_DIR"])/"debug/build").glob("*/*/out"))
    names=['exact_core_engine','exact_plan','exact_route','exact_scene','exact_engine_api','exact_core_plan','contract']
    args=['rustc','--edition=2021','-Awarnings',src,'-o',tmp/'reference']
    for d in sorted(paths):
        args+=['-L',d]
    for name in names:
        args+=['--extern',name+'='+str(libs[name])]
    subprocess.run(args,check=True)
    return subprocess.check_output([tmp/'reference'],text=True)

def from_cargo(tmp, tree, cases):
    args=['cargo','test','--offline','--locked','-p','exact-core-engine','--test','multi_window_1212','--message-format=json']
    print(' '.join(args),flush=True)
    result=subprocess.run(args,cwd=tree,stdout=subprocess.PIPE,text=True,check=True)
    libs={}
    for line in result.stdout.splitlines():
        if not line.startswith('{'): continue
        msg=json.loads(line)
        if msg.get('reason')!='compiler-artifact': continue
        for f in msg['filenames']:
            if f.endswith('.rlib'): libs[msg['target']['name']]=Path(f)
    counts=re.search(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored',result.stdout)
    assert counts and counts.groups()==('8','0')
    return harvest(tmp,cases,libs),dict(command=' '.join(args),passed=8)
