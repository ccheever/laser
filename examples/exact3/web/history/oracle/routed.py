"""Run the same fixture and journey batches on stock and compare their raw outputs."""
import hashlib, json, os, shutil
from pathlib import Path

def files(root):
    return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob('*')) if p.is_file()}

def compare_publications(work,run):
    stock=work/'stock'
    linked=work/'batch'
    root=work/'stock-batch'
    if root.exists(): shutil.rmtree(root)
    root.mkdir()
    env=dict(os.environ,CARGO_TARGET_DIR=str(work/'stock-target'),RUST_TEST_THREADS='2',
             EXACT_ROUTED_TURN_DIR=str(root))
    args=['cargo','test','--offline','--locked','-p','exact-static-web','--test','routed_turn_differential','--','--ignored','--nocapture']
    for kind in ['publish','journeys']:
        run('bun',Path('oracle/batch.mjs').resolve(),kind,cwd=stock,env=env)
        log=run(*args,cwd=stock,env=env)
        assert '1 passed' in log
    for name in ['batch.json','home-actions.json','answers.json']:
        assert (root/name).read_bytes()==(linked/name).read_bytes(),name
    batch=json.loads((root/'batch.json').read_text())
    answers=json.loads((root/'answers.json').read_text())
    assert len(batch['fixtures'])==13 and len(batch['journeys'])==len(answers)==648
    assert all(len(a)==len(j['steps'])+1 for a,j in zip(answers,batch['journeys']))
    expected=files(root/'sites')
    actual=files(linked/'sites')
    for f in batch['fixtures']:
        for profile in ('development','release'):
            assert f['id']+'/'+profile+'/index.html' in expected
    delta=sorted(k for k in actual.keys()|expected.keys() if actual.get(k)!=expected.get(k))
    assert not delta,(len(delta),delta[:20])
    return dict(fixtures=len(batch['fixtures']),publications=26,files=len(actual),
        files_digest=hashlib.sha256(json.dumps(actual,sort_keys=True).encode()).hexdigest(),
        rust_journeys=len(answers),rust_frames=sum(map(len,answers)),
        answers_digest=hashlib.sha256((root/'answers.json').read_bytes()).hexdigest(),browser=False)
