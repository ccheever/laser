"""Run the two former schema discrepancies without the rest of the corpus."""
from pathlib import Path
import os,sys,subprocess,tempfile,shutil,json
sys.path.insert(0,'oracle')
from join import join,stage
import laser_test
folder=Path('repro')
base=join(sorted(Path('.').glob('*.lsrk')))
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as d:
    unit=Path(d)/'visitors.lsrk'
    files=sorted(folder.glob('*.lsrk'))
    stage(unit,base+'\n'.join(path.read_text() for path in files))
    if '--rust' in sys.argv:
        # Keep the private visitor declarations and reference checks
        # unmodified. The known directory tuple replaces volatile stat data.
        tree=Path(d)/'reference'
        shutil.copytree(os.environ['RUST_TREE'],tree,symlinks=True,
                        ignore=shutil.ignore_patterns('.git','target'))
        src=tree/'web/src'
        with (src/'build_record.rs').open('a') as f:
            f.write('\n#[test]\n'+Path('repro/visitors.rs').read_text())

        subprocess.run(['cargo','test','--offline','--locked','-p','exact-static-web',
                        '--lib','web_records_visitors'],cwd=tree,check=True)
    result=subprocess.run(laser_test.command(os.environ['LASER'],unit),capture_output=True,text=True,timeout=600)
    replay=laser_test.report(result,unit)
    print(json.dumps(replay))
    assert replay['ok']
