"""Use Cargo's actual dependency artifacts, including proc-macro paths."""
import json,os,subprocess
from pathlib import Path

def generate(work,run,stage,save):
    result=run('cargo','test','--offline','--locked','--no-run','--message-format=json',
               '--manifest-path',work/'stock/Cargo.toml','-p','exact-static-web','--lib')
    paths=set()
    deps={}
    for rec in map(json.loads,result.splitlines()):
        if rec['reason']!='compiler-artifact': continue
        for file in map(Path,rec['filenames']):
            if file.suffix in ('.rlib','.so','.dylib'): paths.add(str(file.parent))
            if file.suffix=='.rlib' and rec['target']['name'] in ('exact_plan','serde_json'):
                deps[rec['target']['name']]=file
            if file.suffix=='.rlib' and rec['target']['name']=='sha2' and '0.10.' in rec['package_id']:
                deps['sha2']=file
    assert len(deps)==3
    rust=Path(os.environ['RUST_TREE'])/'web/src'
    def original(name,start):
        src=(rust/(name+'.rs')).read_text()
        i=src.index(start)
        return src[i:src.index('\n}',i)+2]+'\n'
    program=original('assets','pub(crate) fn hashed_path')+original('assets','pub(crate) fn url(')
    program+=original('sanitize','pub fn escape_inline_script')
    program+=Path('oracle/generated.rs').read_text().replace('/* value methods */',Path('oracle/value.rs').read_text())
    source=work/'generated.rs'
    source.write_text(program)
    flags=[f'-Ldependency={d}' for d in sorted(paths)]
    for name,file in deps.items(): flags+=['--extern',f'{name}={file}']
    (work/'deps.args').write_text('\n'.join(flags)+'\n')
    run('rustc','--edition=2021','-O',source,'@'+str(work/'deps.args'),'-L',work,
        '-lstatic=imageplan','-lstatic=webimages','-o',work/'generated')
    out=run(work/'generated',work/'resources.tsv',work/'stream.tsv')
    counts=json.loads(out)
    print(counts,flush=True)
    for k in ('literal','resource','paths'):
        assert counts[k]['accepted']+counts[k]['refused']==1000000
    assert counts["collections"]==counts["quotes"]==1_000_000 and counts["cache_hits"]>=counts["collections"]
    stage['generated_entries']=counts
    assert counts['hashed_bytes']>2**32
    save('stream',(work/'stream.tsv').read_text())
    save('resources',(work/'resources.tsv').read_text())

if __name__=='__main__':
    import check
    generate(check.work,check.run,{},check.save)
