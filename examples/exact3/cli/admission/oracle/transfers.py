"""Use the published records unchanged for isolated transfer boundary tests."""
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]

def check(name, sweep):
    source = name + '_transfer.lsrk'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
        for path in (root.parent/'vendor/base/text.lsrk',root.parent/'shared/cli_transfers.lsrk',
                     root/source, root/'oracle'/(name+'_transfer_edges.lsrk')):
            shutil.copy(path,tmp)
        command = f'cat {source} {name}_transfer_edges.lsrk > edges.lsrk && "$LASER" test edges.lsrk --json'
        if sweep:
            return subprocess.call(['kmutate',source,'--root','.', '--run',command,'--jobs','1',
                                    '--max','40','--out',str(root/(name+'-transfer-mutations.tsv'))],cwd=tmp)
        return subprocess.call(command,cwd=tmp,shell=True)

if __name__=='__main__':
    for group in (sys.argv[1:] or ['check']):
        if check(group,os.getenv('XCLI_SWEEP')): sys.exit(1)
