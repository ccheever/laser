"""Additional differential observers in a separate Cargo target.

The stock tests and their support modules stay byte-identical. Never
leave the extra target present for the unmodified integrated run.
"""
import os,re,subprocess
from pathlib import Path
from suites import offline,totals

def audit(work):
    tree=work/'workspace'
    original=(Path(os.environ['RUST_TREE'])/'web/tests/saves.rs').read_text()
    bindings=(work/'webmutation.rs').as_posix()
    extra=Path('oracle/saves/witness.rs').read_text()
    source=original[:original.index('#[test]')]+'''
mod witness {
    mod k {include!("'''+bindings+'''");}
    #[link(name="webmutation",kind="static")] extern "C" {}
'''+extra+'\n}\n'
    from saves.instrument import observers
    source=source[:-2]+Path('oracle/saves/history.rs').read_text()+'}\n'+observers(original)
    host=(Path(os.environ['RUST_TREE'])/'web/src/mutation_host.rs').read_text()
    start=host.index('pub(super) fn mutation_sends')
    actions=host[start:host.index('\n}',start)+2]
    code=Path('oracle/bytecode.rs').read_text().replace('INSERT_MUTATION_SENDS',actions)
    source+='\nmod k {include!("'+bindings+'");}\nmod bytecode {\n'+code+'\n}\n'
    target=tree/'web/tests/mutation_witness.rs'
    log=work/'witness.log'
    cmd=['cargo','test','--offline','--locked','-p','exact-static-web','--test','mutation_witness','--','--nocapture','--test-threads=1']
    target.write_text(source)
    try:
        with log.open('w') as out:
            code=subprocess.run(offline(cmd),cwd=tree,stdout=out,stderr=subprocess.STDOUT).returncode
    finally:target.unlink()
    return observed(work,cmd,code)

def observed(work,cmd,code):
    tree=work/'workspace'
    log=work/'witness.log'
    text=log.read_text()
    counts=totals(text)
    import history_results
    history_results.report_case(work,'linked',log)
    if code and (counts['failures']!=['saves_hourly_distinct_histories'] or
                 'every candidate must resolve to the first equal program history' not in text):
        raise RuntimeError(text[-1600:])
    reports=history_results.reports(tree,text)
    a,b,c=map(int,re.search(r'mutation_support (\d+) (\d+) (\d+)',text).groups())
    assert 0<b<a and c==2*(1<<16)
    histories=[list(map(int,h)) for h in re.findall(r'mutation_histories (\d+) (\d+) (\d+)',text)]
    assert max(h[0] for h in histories)==a and len(histories)==5
    product=list(map(int,re.search(r'mutation_product (\d+) (\d+) (\d+) (\d+)',text).groups()))
    table=__import__('json').loads((tree/'apps/web-fixture/saves/histories.json').read_text())
    assert product[:3]==[a,table['histories'],len(table['ranges'])]
    assert max(histories)==[a,reports['unique'],reports['ranges']['count']]
    assert counts['passed']+counts['failed']==8
    decoded=list(map(int,re.search(r'mutation_actions (\d+) (\d+) (\d+)',text).groups()))
    assert sum(decoded)==1000000 and min(decoded)>0
    walked=list(map(int,re.search(r'mutation_walk (\d+) (\d+)',text).groups()))
    assert sum(walked)==1000000 and min(walked)>0
    return dict(exit=code,reports=reports,walk=walked,view_walk=sum(walked),actions=decoded,histories=histories,product=product,command=' '.join(cmd),tests=counts,candidates=a,blocking=b,replies=c)

def fixtures(work,run,refresh=False):
    import shutil
    root=Path(os.environ['RUST_TREE'])/'web/tests/support'
    s=(root/'saves_product.rs').read_text()
    selected='#[derive(Clone)]\n'+s[s.index('pub struct Scenario'):s.index('pub const PROGRAMS')]
    s=(root/'saves.rs').read_text()
    for name in ('blocking','reply'):
        i=s.index('pub fn '+name+'(')
        selected+=s[i:s.index('\n}',i)+2]+'\n'
    (work/'selected.rs').write_text(selected)
    shutil.copy('oracle/saves/fixtures.rs',work)
    cargo=Path(os.environ['CARGO_TARGET_DIR'])/'debug'
    paths=[cargo/'deps'] if (cargo/'deps').exists() else sorted((cargo/'build').glob('*/*/out'))
    serde=sorted(p for d in paths for p in d.glob('libserde_json-*.rlib'))[0]
    (work/'fixtures-deps.txt').write_text(''.join('-Ldependency='+str(d)+'\n' for d in paths))
    run('rustc','--edition=2021','-O',work/'fixtures.rs','--extern','serde_json='+str(serde),
        '@'+str(work/'fixtures-deps.txt'),'-o',work/'fixtures')
    rows=run(work/'fixtures')
    path=Path('oracle/saves/fixtures.tsv')
    if refresh:path.write_text(rows)
    assert path.read_text()==rows
    return len(rows.splitlines())

def tests(lit):
    import json
    fields=re.findall(r'^\t(\w+): u32$',Path('oracle/saves/rows.lsrk').read_text().split('\n\npub record')[0],re.M)
    cases=[]
    for i,line in enumerate(Path('oracle/saves/fixtures.tsv').read_text().splitlines()):
        op,a,b,c,want=line.split('\t')
        case=[f'pub fn test_web_mutation_save_{i}() -> bool:', 'facets fuel']
        if op=='reply':
            call=f'web_mutation_saved_reply(status: {a}, list: {b}, ticket: {c}, edit dst: buf.as_mut_slice()'
            size=len(want.encode())
            case+=[f'var buf: FixedArray[u8, {size}]=fixed_new()',
                   f'if {call}.take_mut({size-1}))!= -1: return false',
                   f'if {call})!={size}: return false',f'return buf.as_slice().eq_at(0,{lit(want)})']
        else:
            nums=json.loads(c)
            assert len(fields)==len(nums)
            data=', '.join(f'{key}: {num}' for key,num in zip(fields,nums))
            case+=['var rows: FixedArray[WebMutationScenario, 1]=fixed_new()',
                   f'rows[0]=WebMutationScenario({data})',
                   f'return web_mutation_blocking(rows: rows.as_slice(), mode: {lit(a)}, name: {lit(b)})=={want}']
        cases.append('\n\t'.join(case)+'\n')
    return '\n'.join(cases)
