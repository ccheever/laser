"""Exercise a real downstream consumer of the exported files."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from host import counts, hits
from join import join

def run():
    report = json.loads(Path('evidence.json').read_text())
    assert report['source_sha256'] == hashlib.sha256(join()[0].encode()).hexdigest()
    stage = report['integration']
    assert stage['adapter'] == report['rung2']['reference']
    work = Path(os.environ['TMPDIR']).resolve() / 'workspace'
    original = Path(os.environ['RUST_TREE']).resolve()
    test = Path('web/tests/package_admission.rs')
    assert (work/test).read_bytes() == (original/test).read_bytes()
    exe = Path(os.environ['CARGO_TARGET_DIR']).resolve() / 'debug/export-declarations'
    path = work/'modules/registry/declarations'
    assert work != original and (work/'.registry-reference').is_file()
    assert path.is_dir() and not path.is_symlink()
    cmd = ['cargo','test','--offline','--locked','-p','exact-static-web','--test','package_admission']
    env = dict(os.environ, CARGO_NET_OFFLINE='true', EXACT_ROOT=str(work))
    with tempfile.TemporaryDirectory(dir=work) as folder:
        old = Path(folder)/'original'
        hit = Path(folder)/'calls'
        hit.mkdir()
        path.rename(old)
        try:
            path.mkdir()
            subprocess.run([exe],cwd=work,env=dict(env,MR_HITS=str(hit)),check=True)
            called = hits(hit,{'main','schemas','plan','step'})
            def snapshot(p):
                return {f.name:hashlib.sha256(f.read_bytes()).hexdigest() for f in sorted(p.iterdir())}
            output = snapshot(path)
            assert output and output == snapshot(old)
            # Refuse a run that found the original checkout or ignored the fixture.
            probe = path/'device.json'
            probe.rename(Path(folder)/'held')
            negative = subprocess.run(cmd,cwd=work,env=env,capture_output=True,text=True)
            if not (negative.returncode and 'static_publication_preserves_manifest_admission_issues ... FAILED' in negative.stdout):
                raise RuntimeError(negative.stdout[-1500:]+negative.stderr[-2000:])
            (Path(folder)/'held').rename(probe)
            positive = subprocess.check_output(cmd,cwd=work,env=env,text=True)
            result = counts(positive)
            assert result['passed'] and not result['ignored'] and snapshot(path)==output
        finally:
            shutil.rmtree(path)
            old.rename(path)
    stage.update(dependent='exact-static-web (declaration consumer)')
    report['rung3'] = dict(consumer=str(test),commands=['$CARGO_TARGET_DIR/debug/export-declarations',
        ' '.join(cmd)+' [device.json withheld]', ' '.join(cmd)],registry=stage['adapter'],
        consumer_tests=result,missing_declaration_refused=True,k_calls=called,declarations=output)
    mutations=json.loads(Path('oracle/mutations.json').read_text())
    assert mutations['compiler']==report['compiler']
    report['rung2']['named_faults']={k:mutations[k] for k in ('command','refused','sha256')}
    Path('evidence.json').write_text(json.dumps(report,indent=2)+'\n')
    print('Downstream package admission',result)

if __name__=='__main__':
    run()
