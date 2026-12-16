"""End the comparison with trace challenges and an all-objects native link."""
from build import *
import csv, controls, hashlib, ascii, stamps

def sweep_counts():
    allowed=list(csv.DictReader((root/'mutation-survivors.tsv').open(),delimiter='\t'))
    def key(row):return tuple(row[f] for f in ['file','line','was','became'])
    reasons={key(r) for r in allowed if r['reason'].strip()}
    counts={}
    seen=set()
    for src in [root/'measure.lsrk',*sorted((root/'lib').glob('*.lsrk'))]:
        filename=('mutations' if src.stem=='measure' else src.stem)+'.tsv'
        records=list(csv.DictReader((root/'oracle'/filename).open(),delimiter='\t'))
        assert records
        for row in records:
            assert row['file']==src.name
            assert src.read_text().splitlines()[int(row['line'])-1].strip()==row['source'].strip(),row
            if row['result']=='SURVIVED':
                assert key(row) in reasons,row
                seen.add(key(row))
            else:assert row['result']=='refused',row
        counts[src.name]=dict(provenance=stamps.validated(src.stem),seeded=len(records),refused=sum(r['result']=='refused' for r in records))
    assert seen==reasons,seen^reasons
    return counts

def link():
    libs=['libapple_text.a','libappletexttier.a','libbucket.a','libstyled.a','libflow.a','libfonts.a']
    (work/'link.c').write_text('int main(void){return 0;}\n')
    flags=(['-Wl,-force_load,'+lib for lib in libs] if sys.platform=='darwin'
           else ['-Wl,--whole-archive',*libs,'-Wl,--no-whole-archive','-lm'])
    run(['cc','-ffp-contract=off','link.c',*flags,'-o','joined'])
    run(['./joined'])
    return libs

def digest():
    h=hashlib.sha256()
    h.update(os.environ['K_PIN'].encode())
    files=[root/'measure.lsrk',root.parent/'types.lsrk',root/'check.sh',
           *(root.parent/'shared').glob('*.lsrk'),*(root/'vendor').rglob('*.lsrk'),
           *(root/'lib').glob('*.lsrk'),*(root/'records').glob('*.lsrk'),*(root/'oracle').rglob('*'),
           *(root.parent/'oracle'/p for p in ('group.py','vectors_prelude.rs','wasm.js'))]
    for p in sorted(files):
        if p.is_file() and p.suffix not in ('.pyc','.tsv'):
            h.update(str(p.relative_to(root.parent)).encode())
            h.update(p.read_bytes())
    return h.hexdigest()

def cargo_counts(name):
    sections={}
    logs=(work/(name+'.log')).read_text()
    for body in re.split(r'(?m)^ +(?=Running |Doc-tests )',logs)[1:]:
        title=body.splitlines()[0]
        if title.startswith('Doc-tests '):
            key=title.split()[1]+'.doc'
        elif 'Running unittests ' in title:
            key='exact_apple_origin' if 'exact_apple_origin-' in title else 'exact_apple_session'
        else:key=title.split()[1]
        tests=re.findall(r'^test (.+) \.\.\. (ok|FAILED|ignored)$',body,re.M)
        sections[key]=sorted(tests)
    assert sections.get('exact_apple_origin')
    assert all(state=='ok' for _,state in sections['exact_apple_origin'])
    return sections

def audit():
    evidence=root/'evidence.json'
    report=json.loads(evidence.read_text())
    assert report['compiler']==os.environ['K_PIN']
    stock=cargo_counts('stock')
    assert stock==cargo_counts('adapted')
    report['cargo_by_target']={k:{'passed':sum(state=='ok' for _,state in tests),
            'failed':[name for name,state in tests if state=='FAILED']} for k,tests in stock.items()}
    # Count doctests and expected panics too. Their names contain spaces.
    allowed={'applier_and_swift_stay_within_their_ceilings','source_limits_and_session_ownership_hold'}
    failed=sorted(t for v in stock.values() for t,status in v if status=='FAILED')
    assert set(failed)<=allowed,failed
    for scope in ('stock','adapted'):
        summary=report['integrated'][scope]
        assert failed==summary['failed']
        summary['passed']=sum(r['passed'] for r in report['cargo_by_target'].values())
    base=[]
    for item in report['commands']:
        if item['command'].startswith('rustc --edition=2021 --cfg bypass='):break
        item['command']=item['command'].replace(str(root.parent),'$APPLE')
        base.append(item)
    report['commands']=base
    report['negative_controls']=controls.controls()
    report['cargo_binding_trace']=controls.live_trace()
    report["glyph_mutants"]=ascii.challenge()
    report['link']=link()
    report['commands']+=commands
    report['mutation_workflow']='./check.sh mutate'
    report['recorded_mutation_samples']=sweep_counts()
    report['sources_and_vectors_sha256']=digest()
    report['scaffold_lines']={p.name:len(p.read_text().splitlines()) for p in sorted((root/'oracle').rglob('*.rs'))}
    evidence.write_text(json.dumps(report,indent=2)+'\n')
    print(report['negative_controls'],report['link'])
if __name__=='__main__':
    if 'preflight' in sys.argv:
        stage()
        print('Verified mutation inputs for',len(sweep_counts()),'files',flush=True)
    elif 'mutate' in sys.argv:print(sweep_counts())
    else:audit()
