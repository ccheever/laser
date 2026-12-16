"""Replay only the affected module during kmutate. The full check covers the join."""
import os, subprocess, sys, tempfile, shutil
from pathlib import Path
from render import history, mounts
module=sys.argv[1]
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as directory:
    dest=Path(directory)
    body=Path(module+'.lsrk').read_text()
    if module=='history':
        shutil.copyfile(Path(os.environ['SES_PARENT'])/'types.lsrk',dest/'types.lsrk')
        tests=history()
    elif module=='mount':
        for path in Path('vendor/base').glob('*.lsrk'):
            shutil.copyfile(path,dest/path.name)
        parts=body.splitlines()
        body='\n'.join([*parts[:2],Path('vendor/base/text.lsrk').read_text().replace('@export_abi\n','').replace('pub fn ','fn '),
            Path('vendor/host/writer.lsrk').read_text(),Path('vendor/host/identity.lsrk').read_text(),*parts[2:]])
        tests=mounts()
    elif module=='reply':
        body=Path('vendor/studio/board.lsrk').read_text()+'\n'+body
        tests=Path('oracle/reply_test.lsrk').read_text()
    elif module=='scene':
        tests=Path('oracle/scan_test.lsrk').read_text()
    else:
        tests=Path('oracle/board_test.lsrk').read_text()
        if module=='board':
            tests=tests[:tests.index('pub fn test_ses_selection_style_publish')]+tests[tests.index('pub fn test_ses_selection_board_guard'):]
        else:
            tests=tests[tests.index('pub fn test_ses_selection_style_publish'):tests.index('pub fn test_ses_selection_board_guard')]
            tests+=Path('oracle/style_extra.lsrk').read_text()
            shutil.copyfile('vendor/base/text.lsrk',dest/'text.lsrk')
            (dest/'editing.lsrk').write_text('from "text.lsrk" import base_scalar, base_validate, base_whitespace\n'+Path('vendor/session/lines.lsrk').read_text())
    for name in ('scene','style','board'):
        extra=Path('oracle/'+name+'_vectors.lsrk')
        if name==module and extra.exists(): tests+='\n'+extra.read_text()
    (dest/'trial.lsrk').write_text(body+'\n'+tests)
    subprocess.run([os.environ['LASER'],'build','trial.lsrk','--lean','--release','--target=wasm32','-o','trial.wasm'],cwd=dest,check=True)
    result=subprocess.check_output(['node','vendor/session/wasm.js',dest/'trial.wasm'],timeout=25)
    assert int(result)==tests.count('pub fn test_')>0
