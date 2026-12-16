"""Stage the missing-producer probes without editing any producer."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
cli = root.parent
sys.path.insert(0, str(cli/'driver/oracle'))
sys.dont_write_bytecode = True
from stage import compile_call, join

with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as name:
    work = Path(name)
    for folder in [root, root/'vendor/base', root/'vendor/plan', root/'repro']:
        for src in folder.glob('*.lsrk'):
            shutil.copy(src, work)
    for src in [cli/'shared/shared.lsrk', cli/'shared/compile_call.lsrk',
                cli/'shared/diagnostics.lsrk', cli/'edits/replacements.lsrk',
                cli.parents[1]/'base/snapshot/007/digest.lsrk']:
        shutil.copy(src, work)
    driver = join([compile_call(), 'from "diagnostics.lsrk" import cli_diagnostic',
                   (cli/'driver/compile.lsrk').read_text()])
    (work/'driver.lsrk').write_text(driver)
    entries = ['main.lsrk', 'build.lsrk', 'build_ts.lsrk', 'ahead.lsrk',
               'build_refusals.lsrk', 'build_warnings.lsrk', 'it_main.lsrk']
    result = subprocess.run([os.environ['LASER'], 'test', *entries, '--json'],
                            cwd=work, stdout=subprocess.PIPE, text=True)
    print(result.stdout)
    result.check_returncode()
    report = json.loads(result.stdout)
    assert report['ok'] and report['passed'] == len(entries)
    assert [(Path(e['path']).name, e['status']) for e in report['entries']] == [
        (entry, 'complete') for entry in entries]
