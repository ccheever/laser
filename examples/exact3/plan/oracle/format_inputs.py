"""Harvest actual decoder calls from pinned tests into per-test scratch files."""
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

root = Path(os.environ['RUST_TREE'])
tools = Path(__file__).parent
release = Path(os.environ['CARGO_TARGET_DIR'])/'release'
deps = sorted({str(f.parent) for f in release.rglob('*.rlib')})
out = Path.cwd()/'format-inputs'
out.mkdir()
report = {}
for group in ('launch_set','query','list_maxima','format'):
    text = (root/f'plan/tests/{group}.rs').read_text()
    # The ignored binary-symbol inspection belongs to an unstripped Rust executable.
    if group=='list_maxima':
        text, ignored = text.split('#[path = "support/collection_symbols.rs"]')
        assert ignored.count('#[ignore')==ignored.count('#[test]')==1
    names = re.findall(r'#\[test\]\nfn (\w+)\(\) \{',text)
    assert len(names)==text.count('#[test]') and names
    text = text.replace('#[test]\n','').replace('Plan::decode','capture::decode')
    text = text.replace('plan.check_code(Code {','capture::check_code(&plan, Code {')
    if group=='launch_set':
        # Leave function arguments to the allocation counters untouched.
        text = text.replace('Set::derive(&','capture::launch(&')
        text = text.replace('linear_by(Set::derive,','linear_by(capture::launch,')
        text = text.replace('lawful(Set::derive,','lawful(capture::launch,')
        mark = 'let [live, peak] = LIVE.with(Cell::get);'
        assert text.count(mark)==1
        text = text.replace(mark,mark+' capture::record_launch(plan, &set);')
        text = text.replace('use exact_plan::launch_set::is_readonly_graphql_document as readonly;',
                            'use capture::readonly;')
    text += '\n'+(tools/'format_inputs.rs').read_text()+'\nfn main(){\n'
    for name in names:
        text += f'capture::start("{name}"); {name}();\n'
    work = out/group
    work.mkdir()
    (work/'test.rs').write_text(text+'}\n')
    cmd = [os.environ['PLAN_RUSTC'],'--edition=2021','-C','panic=abort','-C','opt-level=2',
           '-A','dead_code','test.rs','--extern','exact_plan='+str(release/'libexact_plan.rlib'),
           *['-Ldependency='+p for p in deps],'-o','run']
    if group=='list_maxima':
        cmd.extend(['--extern','sha2='+str(sorted(release.rglob('libsha2-*.rlib'))[0])])
    subprocess.run(cmd,cwd=work,check=True)
    subprocess.run(['./run'],cwd=work,check=True)
    types = ['owned','lent','admitted','terminal','check_code','launch','readonly']
    counts = Counter()
    digest = hashlib.sha256()
    for name in names:
        data = (work/(name+'.bin')).read_bytes()
        digest.update(name.encode()+b'\0'+len(data).to_bytes(8,'little')+data)
        pos = 0
        while pos<len(data):
            kind = data[pos]
            counts[types[kind]]+=1
            pos+=17
            for field in range(3):
                n=int.from_bytes(data[pos:pos+4],'little')
                pos+=4+n
                assert pos<=len(data)
            if kind<5:
                counts['refused' if n else 'accepted']+=1
        counts['tests_with_calls']+=bool(data)
    report[group] = dict(tests=len(names),counts=counts,sha256=digest.hexdigest())
    print(group,report[group],flush=True)
(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
