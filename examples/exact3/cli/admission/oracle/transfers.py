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
        def function(file,name):
            text=(root.parent/file).read_text()
            start=text.index('fn '+name+'(')
            return text[start:text.index('\n\n',start)]+'\n'
        support=''
        if name!='check':
            loans=(root/'check_transfer.lsrk').read_text()
            support+=loans[loans.index('fn xcli_loan_has'):loans.index('// A flat result')]
        if name=='module':
            for dep in ('pull','radix'):
                shutil.copy(root.parent/'vendor/base'/(dep+'.lsrk'),tmp)
            for file,fn in [('manual/words.lsrk','xcli_copy'),('parse/output.lsrk','xcli_p_b'),
                            ('vendor/base/number.lsrk','base_digits'),('parse/refusals.lsrk','xcli_p_decimal'),
                            ('fix/records.lsrk','xcli_f_syntax')]:
                support+=function(file,fn)
        (Path(tmp)/'support.lsrk').write_text(support)
        command = f'cat {source} support.lsrk {name}_transfer_edges.lsrk > edges.lsrk && "$LASER" test edges.lsrk --json'
        if sweep:
            if name=='check' and sweep=='kmutate':
                return subprocess.call(['kmutate',source,'--root','.', '--run',command,'--jobs','1',
                                        '--max','40','--out',str(root/(name+'-transfer-mutations.tsv'))],cwd=tmp)
            import transfer_sweep
            return transfer_sweep.run(root,Path(tmp),name)
        return subprocess.call(command,cwd=tmp,shell=True)

if __name__=='__main__':
    for group in (sys.argv[1:] or ['check','module','fmt','buffer']):
        if check(group,os.getenv('XCLI_SWEEP')): sys.exit(1)
