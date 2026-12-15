"""Replace the three invalid ..<= mutations with legal last-iteration omissions."""
import json, os, re, subprocess
from pathlib import Path

def verify(work):
    src=(work/'replay.lsrk').read_text()
    results={}
    for file,number,bound,kind in [
        ('census',59,'urls.len','census'),
        ('documents',104,'rows.len/4','boot'),
        ('runtime',6,'text.len','runtime')
    ]:
        name=file+'.lsrk'
        lines=Path(name).read_text().splitlines()
        line=lines[number-1]
        assert line.strip()=='for j in 0..<'+bound+':'
        before='\n'.join(lines[number-2:number])
        assert src.count(before)==1
        omit='if j+1=='+bound+': break'
        after=before+'\n'+line[:line.index('for')]+'\t'+omit
        path=work/('omit_'+file+'.lsrk')
        path.write_text(src.replace(before,after))
        p=subprocess.run([os.environ['LASER'],'test',path,'--json'],text=True,capture_output=True)
        if not p.stdout.startswith('{'): raise RuntimeError(p.stderr[-600:]+p.stdout[-600:])
        r=json.loads(p.stdout)
        assert p.returncode and r['failed'] and not r['fuel_exhausted'],name
        failed=[row['test'] for row in r['failures']
                if re.fullmatch('test_web_split_'+kind+r'_\d+',row['test'])
                and row['pilot']=='Ok(0)' and row['o3_success'] and row['checked_success']
                and all(row[arm]==row['test']+' 0 0' for arm in ('native-o3','native-asan-ubsan'))]
        assert failed,(name,r['failures'][:1])
        results[name]=dict(line=number,insert=omit,witness=failed[0])
        print(name,failed[0],flush=True)
    (work/'range-results.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

if __name__=='__main__': verify(Path(os.environ['TMPDIR']))
