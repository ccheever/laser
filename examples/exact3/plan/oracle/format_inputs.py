"""Harvest actual decoder calls from pinned tests into per-test scratch files."""
from collections import Counter
import hashlib
import builder_inputs
import launch_work
import sys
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
builder = sys.argv[1:]==['builder']
fixtures = sys.argv[1:]==['format']
codec = sys.argv[1:]==['codec'] or fixtures
if fixtures:
    sys.path.insert(0,str(tools.parent/'format/oracle'))
    import extras
launch = sys.argv[1:]==['launch']
if launch:
    sys.path.insert(0,str(tools.parent/'launch/oracle'))
    import seeds
assert builder or codec or launch or len(sys.argv)==1
groups = ('collection','served_extended','collection_add_id','collection_allocation','launch_set','query','list_maxima','format')
for group in groups[-3:] if builder or codec else ('launch_set',) if launch else groups:
    text = (root/f'plan/tests/{group}.rs').read_text()
    # The ignored binary-symbol inspection belongs to an unstripped Rust executable.
    if group=='list_maxima':
        text, ignored = text.split('#[path = "support/collection_symbols.rs"]')
        assert ignored.count('#[ignore')==ignored.count('#[test]')==1
    if group=='collection':
        left, right = text.split('#[path = "support/collection_symbols.rs"]')
        ignored, rest = right.split('/// Push a record type',1)
        assert ignored.count('#[ignore')==ignored.count('#[test]')==1
        text=left+'/// Push a record type'+rest
        projected=(root/'plan/tests/collection/projected_order.rs').read_text()
        assert projected.startswith('use super::*;')
        text=text.replace('#[path = "collection/projected_order.rs"]\nmod projected_order;',
                          projected.removeprefix('use super::*;'))
    if group=='collection_allocation':
        text, ignored = text.split('#[test]\n#[ignore')
        assert '#[test]' not in ignored
        mark = 'let (_, allocations) = WATCH.with(|watch| watch.replace((0, 0)));'
        assert text.count(mark)==2
        a,b,c=text.split(mark)
        text=a+mark+' capture::record_code(&plan,code,&result);'+b+mark
        text+=' capture::record_collection(7,&bytes,Admission::Open,&result);'+c
    else:
        text=text.replace('CollectionPlan::decode','capture::selected_decode')
        text=text.replace('CollectionPlan::encode','capture::selected_encode')
    names = re.findall(r'#\[test\]\nfn (\w+)\(\) \{',text)
    assert len(names)==text.count('#[test]') and names
    text = re.sub(r'\bPlan::decode','capture::decode',text.replace('#[test]\n',''))
    text = text.replace('plan.check_code(Code {','capture::check_code(&plan, Code {')
    if group=='launch_set':
        # Leave function arguments to the allocation counters untouched.
        text = text.replace('Set::derive(&','capture::launch(&')
        text = text.replace('linear_by(Set::derive,','linear_by(capture::launch,')
        text = text.replace('lawful(Set::derive,','lawful(capture::launch,')
        text = launch_work.instrument(text)
        text = text.replace('use exact_plan::launch_set::is_readonly_graphql_document as readonly;',
                            'use capture::readonly;')
    capture=(tools/'format_inputs.rs').read_text()
    capture=capture.rstrip()[:-1]+(tools/'projections.rs').read_text()+'}\n'
    if group=='launch_set':
        capture=capture.rstrip()[:-1]+(tools/'launch_work.rs').read_text()+'}\n'
    if group=='format':
        text=text.replace('use exact_plan::asm::Asm;', 'use capture::{PlanProbe,Finish,Shape};\nuse exact_plan::asm::Asm;',1)
        text=text.replace('asm.finish()', 'capture::jump(asm)')
        for key in ('validate','structure','finish','conforms'):
            text=text.replace('.'+key+'(','.tap_'+key+'(')
        text=text.replace('Value::from_bytes(', 'capture::value(').replace('Value::decode(', 'capture::read_value(')
        text=text.replace('Reader::new(&bytes).count()', 'capture::count(&bytes)')
        text=text.replace('FORMAT_DIGEST, 0x9b9df4f7f2bff7fe', 'capture::digest(), 0x9b9df4f7f2bff7fe')
        capture=capture.rstrip()[:-1]+(tools/'format_probes.rs').read_text()+'}\n'
    if fixtures:
        text,capture = extras.instrument(group,text,capture)
    if launch:
        text,capture = seeds.instrument(group,text,capture)
        names.append(seeds.EXTRA)
    if builder:
        text = builder_inputs.instrument(text)
        capture = capture.replace('begin_rows(name);','begin_rows(name); crate::builder_inputs::start(name);')
    text += '\n'+capture+'\nfn main(){\n'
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
    if group=='launch_set':
        costs = launch_work.verify(work)
        (out/'costs.json').write_text(json.dumps(costs,indent=2)+'\n')
    types = ['owned','lent','admitted','terminal','check_code','launch','readonly',
             'selected','extended','flat','encode','snapshot','validate','structure','finish',
             'conforms','value','read_value','count','jump','digest']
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
            if kind>=12:
                counts['extra_errors']+=bool(n)
            elif kind not in (5,6):
                counts['refused' if n else 'accepted']+=1
        counts['tests_with_calls']+=bool(data)
    report[group] = dict(tests=len(names),counts=counts,sha256=digest.hexdigest())
    print(group,report[group],flush=True)
(out/'report.json').write_text(json.dumps(report,indent=2)+'\n')
if builder:
    builder_inputs.report(out,report)
