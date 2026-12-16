"""Fingerprint the mutation inputs and link one Rust probe for all faults."""
import csv, hashlib, json, os, re, subprocess as sp, sys
from pathlib import Path
from join import src, join
from replay import tests, edges

oracle=src/'oracle'
files=(src/'sources.txt').read_text().splitlines()
def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def fingerprint(pin):
    # Effective K includes the declarations selected from the other groups.
    # Record the checked-in bytes as well as the actual replay and Rust output.
    paths=[src/'sources.txt',*(src/f for f in files),*oracle.glob('*.rs'),
           oracle/'mutate.sh',oracle/'replay.py',oracle/'join.py',oracle/'faults.py',
           *oracle.glob('*.lsrk'),*oracle.glob('*.txt'),*oracle.glob('adapter/*.rs'),
           oracle/'adapter/install.py',*(src/'vendor').rglob('*'),
           *(src.parent/'vendor/base').rglob('*')]
    walk=src.parent/'walk/oracle/adapter'
    paths.extend(walk/f for f in ('project.py','locations.py','bounds.rs','locations.rs'))
    hashes={str(p.relative_to(src.parent)):digest(p) for p in sorted(paths) if p.is_file()}
    hashes.update(compiler=pin,exact3=os.environ['EXACT3_PIN'],
                  joined=hashlib.sha256(join().encode()).hexdigest(),
                  replay=hashlib.sha256((''.join(tests())+''.join(edges())).encode()).hexdigest(),
                  reference=digest(Path('ref.txt')))
    return hashes

def read_rows(path):
    with path.open() as f:
        return list(csv.DictReader(f,delimiter='\t',quoting=csv.QUOTE_NONE))

def key(r):
    return tuple(r[k] for k in ('file','line','was','became'))

def recheck(run,rows):
    # Keep kmutate's raw results. For a surviving line with a new test,
    # repeat just that edit in a fresh join. Require a real test failure,
    # never a rejected entry, timeout or unrelated compiler failure.
    extra=(oracle/'regressions.lsrk').read_text()
    def trial(name,code):
        path=run/(name+'.lsrk')
        path.write_text(code+extra)
        proc=sp.run([os.environ['LASER'],'test',path.name,'--pilot-fuel','200000000',
                     '--native-timeout-ms','3600000','--json'],cwd=run,stdout=sp.PIPE)
        log=json.loads(proc.stdout)
        assert not log['entry_errors'] and not log['fuel_exhausted'],log
        assert [(e['path'],e['status']) for e in log['entries']]==[(path.name,'complete')],log
        if name=='control':
            assert not proc.returncode and log['ok'] and log['passed'] and not log['failed']
        else:
            assert proc.returncode and not log['ok'] and log['failed'],name
        return dict(case=name,program=digest(path),passed=log['passed'],
                    failures=[t['test'] for t in log['failures']])
    original=join()
    report=[trial('control',original)]
    same=[key(r) for r in read_rows(src/'mutation-survivors.tsv')]
    for r in rows:
        if r['result']!='SURVIVED':continue
        if key(r) in same:
            same.remove(key(r))
            continue
        file,line,old,new=key(r)
        text=(src/file).read_text()
        lines=text.splitlines(True)
        at=int(line)-1
        assert lines[at].strip()==r['source'] and lines[at].count(old)==1,r
        lines[at]=lines[at].replace(old,'' if new=='(removed)' else new)
        assert original.count(text)==1
        name=Path(file).stem+'_'+line
        result=trial(name,original.replace(text,''.join(lines)))
        result['edit']=key(r)
        report.append(result)
    (run/'rechecks.json').write_text(json.dumps(report,indent=2)+'\n')

def results(path):
    rows=read_rows(path)
    reasons=read_rows(src/'mutation-survivors.tsv')
    assert all(r['reason'].strip() for r in reasons)
    remaining=[key(r) for r in reasons]
    control,*edits=json.loads((path.parent/'rechecks.json').read_text())
    assert control['passed'] and not control['failures']
    for e in edits:
        assert e['failures'] and len(e['failures'])+e['passed']==control['passed']
        remaining.append(tuple(e['edit']))
    for r in rows:
        assert r['file'] in files and r['result'] in ('refused','SURVIVED'),r
        if r['result']=='SURVIVED':
            assert key(r) in remaining, r
            remaining.remove(key(r))
    assert not remaining,remaining
    assert all(sum(r['file']==f for r in rows)==40 for f in files)
    return rows

def valid(pin):
    cache=oracle/'mutation-cache.json'
    if not cache.exists():return False
    data=json.loads(cache.read_text())
    return (data['compiler']==pin and data['inputs']==fingerprint(pin)
        and data['results']==digest(oracle/'mutations.tsv')
        and data['rechecks']==digest(oracle/'rechecks.json')
        and data['review']==digest(src/'mutation-survivors.tsv'))

def make_probe(run):
    # The adapter was compiled for the clean integration suite. Remove
    # the bundled K object so only the fault copy can satisfy the ABI.
    here=Path.cwd()
    libs=[Path(f) for l in Path('cargo.log').read_text().splitlines() if l.startswith('{"reason":') for f in json.loads(l).get('filenames',[]) if f.endswith('.rlib')]
    deps=[x for d in sorted({p.parent for p in libs}) for x in ('-L',f'dependency={d}')]
    Path('fault_probe.rs').write_text(Path('probe.rs').read_text()+"""
#[unsafe(no_mangle)]
pub extern "C" fn scope_probe(){
    main();
    std::io::Write::flush(&mut std::io::stdout()).unwrap();
}
""")
    lib=run/'libprobe.a'
    sp.run(['rustc','--edition=2024','-O','-Cpanic=abort','--crate-type=staticlib','fault_probe.rs',*deps,'-L',here,'--extern','contract_syntax=libadapt.rlib','-o',lib],check=True)
    members=sp.check_output(['ar','t','libscope.a'],text=True).splitlines()
    assert members
    sp.run(['ar','d',lib,*members],check=True)
    assert not set(members).intersection(sp.check_output(['ar','t',lib],text=True).splitlines())
    (run/'ref.txt').write_bytes(Path('ref.txt').read_bytes())

def record(pin,run):
    flat=run/'mutations.tsv'
    with flat.open('w') as out:
        for i,f in enumerate(files):
            lines=(run/(f+'.tsv')).read_text().splitlines(True)
            out.writelines(lines[1:] if i else lines)
    recheck(run,read_rows(flat))
    results(flat)
    data=dict(compiler=pin,inputs=fingerprint(pin),results=digest(flat),
              rechecks=digest(run/'rechecks.json'),review=digest(src/'mutation-survivors.tsv'))
    (run/'mutation-cache.json').write_text(json.dumps(data,indent=2)+'\n')

if __name__=='__main__':
    pin=re.search(r'git=(\w+)',sp.check_output([os.environ['LASER'],'--version'],text=True)).group(1)
    assert pin==os.environ['K_PIN']
    if valid(pin):
        print('Reusing verified sweep',digest(oracle/'mutation-cache.json'))
        root=oracle
    else:
        import tempfile
        root=Path(tempfile.mkdtemp(dir=Path.cwd(),prefix='faults.'))
        print(root,flush=True)
        make_probe(root)
        sp.run(['bash',oracle/'mutate.sh',root,*files],check=True)
        record(pin,root)
    rows=results(root/'mutations.tsv')
    print(json.dumps(dict(
        counts={f:sum(r['file']==f for r in rows) for f in files},
        refused=len(rows)-len(read_rows(src/'mutation-survivors.tsv')),
        refused_on_recheck=len(json.loads((root/'rechecks.json').read_text()))-1,
        equivalent=len(read_rows(src/'mutation-survivors.tsv')),
        cache=digest(root/'mutation-cache.json'))))
