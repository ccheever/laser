from pathlib import Path
from join import join
from requests import replay
import sys,os,re,subprocess,tempfile

def checks():
    cases=Path('oracle/segments.tsv').read_text().splitlines()
    tests='pub fn test_segments() -> bool:\n'
    for row in cases:
        text,value=row.split('\t')
        tests+=f'\tif ss_segment(b"{text}")!={value}: return false\n'
    tests+='\treturn true\n'
    tests+=replay(Path('oracle/requests.tsv').read_text())
    tests+='\n'+Path('oracle/private.lsrk').read_text()
    import extra
    tests+=extra.checks()
    return tests

if __name__=='__main__':
    tests=checks()
    names=re.findall(r'^pub fn (test_\w+)\(',tests,re.M)
    suite=join()+'\n'+tests+'\npub fn ss_all() -> u32:\n\tfacets no_gc, fuel\n'
    suite+=''.join(f'\tif not {n}(): return {i}\n' for i,n in enumerate(names,1))+'\treturn 0\n'
    with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as root:
        path=Path(root)/'fault.lsrk'
        path.write_text(suite)
        result=subprocess.check_output([os.environ['LASER'],'run',path,'--entry','ss_all'],text=True).strip()
        if result!='0':
            print(names[int(result)-1])
            sys.exit(1)
