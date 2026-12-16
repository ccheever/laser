"""One native replay of the selected module, or all three arms on a survivor."""
from pathlib import Path
import tempfile,sys,re,os
import check

def run(subject,fast):
    tests=check.replays(subject)[subject]
    body=check.program(subject)+tests
    with tempfile.TemporaryDirectory(dir=check.tmp) as work:
        check.tmp=Path(work)
        if not fast:
            check.probe(body)
            return
        names=re.findall(r'^pub fn (test_\w+)\(\) -> bool:',tests,re.M)
        assert names and len(names)==tests.count('fn test_')
        body+='\npub fn ce_data_fast() -> u32:\n'
        for name in names:
            body+='\tif not '+name+'(): return 0\n'
        (check.tmp/'fast.lsrk').write_text(body+'\treturn 1\n')
        output=check.run(check.laser,'run','fast.lsrk','--entry','ce_data_fast',cwd=check.tmp)
        assert output.strip()=='1',output

if __name__=='__main__':
    run(os.environ['CE_SUBJECT'],sys.argv[1]=='fast')
