"""Exercise two callers of Rows and check the remaining ABI limitation."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

here=Path(__file__).resolve().parent
rust=Path(os.environ['RUST_TREE']).resolve()
laser=os.environ['LASER']
shared=here.parents[1]/'shared'

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as folder:
    work=Path(folder)
    for name in ['rows.lsrk','records.lsrk']:
        shutil.copy(shared/name,work)
    for name in ['replace.rs','replace.lsrk','row_loan.lsrk']:
        shutil.copy(here/name,work)
    # Use exactly the Rust module emitted by the pinned build, without
    # the adapter. This is the operation the caller is free to perform.
    code=(rust/'plan/build/rows.rs').read_text()
    (work/'stock_rows.rs').write_text(code.split('r#"',1)[1].split('"#,',1)[0])
    subprocess.run(['rustc','--edition=2021','--test','replace.rs','-o','stock'],cwd=work,check=True)
    subprocess.run(['./stock'],cwd=work,check=True)
    report=json.loads(subprocess.check_output([laser,'test','replace.lsrk','--json'],cwd=work))
    assert report['test_report_version']==2 and report['ok'] and not report['entry_errors']
    assert set(report['arms'])=={'pilot','native-o3','native-asan-ubsan'}
    assert report['passed']==1 and not report['failed'] and not report['fuel_exhausted']
    entry,=report['entries']
    assert entry['path']=='replace.lsrk' and entry['status']=='complete' and not entry['error']
    print(entry['tests'],report['arms'])
    trial=subprocess.run([laser,'build','row_loan.lsrk','--target=native64','--lean','--release',
                          '--emit-abi','row-abi','--static-lib','row.a'],
                         cwd=work,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    print(trial.stdout)
    assert trial.returncode==1 and 'LSR1012' in trial.stdout and 'cannot move caller-owned parameter' in trial.stdout
