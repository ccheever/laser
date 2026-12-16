"""Run both file storage modules against the complete input width probe."""
from pathlib import Path
import json,shutil,subprocess,tempfile,os

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    for name in ['shared/fix_file.lsrk','fix/file_name.lsrk','fix/oracle/file_name.mjs']:
        shutil.copy(name,tmp)
    args=[os.environ['LASER'],'build','file_name.lsrk','--release','--lean','--target=wasm32',
          '--wasm-export','laser_xcli_fix_name_store','--wasm-export','laser_xcli_fix_name_load','--json']
    report=json.loads(subprocess.check_output(args,cwd=tmp))
    assert report['ok'] and report['verification_mode']=='lean4'
    subprocess.run(['node','file_name.mjs','names'],cwd=tmp,check=True)
