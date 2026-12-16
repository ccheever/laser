"""Reapply only the surviving non-equivalent edits, with extra fixed cases."""
from pathlib import Path as P
import subprocess,tempfile,sys,os,shutil,csv
from fast import suite
with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
    k=P(tmp)/'probe.lsrk'
    shutil.copy('fields.lsrk',k.parent)
    main=suite('sky')
    main=main.replace('@export_abi\npub fn replay()',P('oracle/thresholds.lsrk').read_text()+'\n@export_abi\npub fn replay()')
    main=main.replace('pub fn replay() -> u32:\n','pub fn replay() -> u32:\n\tif not test_thresholds(): return 100\n')
    def run(text):
        k.write_text(text)
        return int(subprocess.check_output([os.environ['LASER'],'run',k,'--entry','replay']))
    assert run(main)==0
    lines=P('sky.lsrk').read_text().splitlines()
    for row in csv.DictReader(open('oracle/sky.tsv'),delimiter='\t'):
        n=int(row['line'])
        if row['result']!='SURVIVED' or n==25:continue
        line=lines[n-1]
        assert row['was'] in line
        base=P('sky.lsrk').read_text().split('\n',1)[1]
        assert base in main
        mutant=lines.copy()
        mutant[n-1]=line.replace(row['was'],row['became'],1)
        code=run(main.replace(base,'\n'.join(mutant[1:])+'\n'))
        assert code==100,(row,code)
        print(n,'refused',flush=True)
