"""Check a separate importing client, including execution of optimized Wasm."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def check_shared(root, work):
    work.mkdir(parents=True, exist_ok=True)
    for src in (root/'shared').glob('*.lsrk'):
        shutil.copyfile(src, work/src.name)
    def laser(*args):
        p=subprocess.run([os.environ['LASER'], *args, '--json'],cwd=work,text=True,capture_output=True)
        if p.returncode:
            raise RuntimeError(p.stdout[:1800]+p.stderr[:1300])
        out=json.loads(p.stdout)
        assert out['ok']
        return out
    report={}
    for client,entry in [('admission_tests','xcli_test_context'),('receipt_tests','xcli_test_receipt'),('host_pack_tests','xcli_test_host'),('build_options_tests','xcli_test_build_options'),('step_output_tests','xcli_test_step_output'),('sign_bundle_tests','xcli_test_sign'),('android_staging_tests','xcli_test_android'),('builder_stderr_tests','xcli_test_stderr'),('migration_files_tests','xcli_test_files'),('admission_sites_tests','xcli_test_site_map'),('admission_guidance_tests','xcli_test_guidance'),('fix_file_tests','xcli_test_fix_file'),('fix_asked_tests','xcli_test_asked'),('fix_item_tests','xcli_test_item'),('fix_outcome_tests','xcli_test_outcome'),('fix_reason_tests','xcli_test_reason'),('fix_written_tests','xcli_test_written'),('fix_rows_tests','xcli_test_rows'),('fix_controller_tests','xcli_test_controller')]:
        source=client+'.lsrk'
        sources=[source]
        if client=='fix_reason_tests':
            sources.append('fix_reason.lsrk')
        tests=laser('test', *sources)
        assert tests['test_report_version']==2 and not tests['entry_errors']
        assert [(e['path'],e['status']) for e in tests['entries']]==[(path,'complete') for path in sources]
        assert sum(len(e['tests']) for e in tests['entries'])==tests['passed']+tests['failed']
        assert tests['passed'] and not tests['failed'] and not tests['fuel_exhausted']
        targets={}
        for target,flags in [('native',['--static-lib',client+'.a']),
                             ('wasm32',['--target=wasm32','--wasm-export','laser_'+entry])]:
            info=laser('build',source,'--release','--lean',*flags)
            assert info['verification_mode']=='lean4'
            targets[target]=dict(approved=info['lean_approved'],residual=info['lean_total']-info['lean_approved'])
        subprocess.run(['node','-e','''
const assert=require('node:assert/strict');
WebAssembly.instantiate(require('fs').readFileSync(process.argv[1])).then(({instance:{exports:k}})=>{
    const address=k.memory.grow(1)*65536;
    assert.equal(k[process.argv[2]](address),0);
    assert.equal(new Uint8Array(k.memory.buffer)[address],1);
});
''',client+'.wasm','laser_'+entry],cwd=work,check=True)
        report[client]=dict(tests=tests['passed'],arms=tests['arms'],**targets)
    return report


if __name__=='__main__':
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as work:
        print(json.dumps(check_shared(Path(__file__).resolve().parents[1],Path(work)),indent=2))
