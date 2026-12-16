"""Require runnable counterexamples, distinct from syntax rejections by kmutate."""
import hashlib, json, os, re, subprocess
from pathlib import Path
from entries import complete

def verify(work):
    src=(work/'websplit.lsrk').read_text()
    tests=(work/'replay.lsrk').read_text()
    helper=tests[tests.index('fn web_split_words'):].split('pub fn test_')[0]
    results={}
    for tag,file,kind,before,after in [
        ('m2','documents','chain','if route!=0: r=0','if route>1: r=0'),
        ('m3','documents','admitted','admit=docs.len>3','admit=docs.len>=3'),
        ('m4','arms','boot','b==60 or b==62 or b==226','b==60 or b==226'),
        ('empty_tab','documents','tab','if panel==0: return 0','if panel==0 or tab.len==0: return 0'),
        ('last_template','census','census','var hi=urls.len','var hi=urls.len\n\tif hi>0: hi=hi-1'),
        ('last_import','documents','boot','for j in 0..<rows.len/4:\n\t\tlet at=j*4+2',
         'for j in 0..<rows.len/4:\n\t\tif j+1==rows.len/4: break\n\t\tlet at=j*4+2'),
        ('last_byte','runtime','runtime','for j in 0..<text.len:\n\t\tdst[pos+j]=text[j]',
         'for j in 0..<text.len:\n\t\tif j+1==text.len: break\n\t\tdst[pos+j]=text[j]')
    ]:
        name=file+'.lsrk'
        body=Path(name).read_text()
        assert body.count(before)==src.count(before)==1,tag
        number=body.count('\n',0,body.index(before))+1
        # Use only the Rust-harvested cases of this family, never a hand-written
        # expected result. The unchanged complete suite ran before this step.
        cases=re.findall(r'^pub fn test_web_split_'+kind+r'_\d+\(.*?(?=^\S|\Z)',tests,re.M|re.S)
        assert cases,kind
        path=work/('omit_'+tag+'.lsrk')
        path.write_text(src.replace(before,after)+'\n'+helper+'\n'.join(cases))
        p=subprocess.run([os.environ['LASER'],'test',path,'--json'],text=True,capture_output=True)
        if not p.stdout.startswith('{'): raise RuntimeError(p.stderr[-600:]+p.stdout[-600:])
        r=json.loads(p.stdout)
        complete(r,path)
        assert p.returncode and r['failed'] and not r['fuel_exhausted'] and r['failed']+r['passed']==len(cases),(tag,p.stdout[:450])
        failed=[row['test'] for row in r['failures']
                if row['pilot']=='Ok(0)' and row['o3_success'] and row['checked_success']
                and all(row[arm]==row['test']+' 0 0' for arm in ('native-o3','native-asan-ubsan'))]
        assert failed,(name,r['failures'][:1])
        results[tag]=dict(file=name,line=number,was=before,became=after,witnesses=failed,
                          sha256=hashlib.sha256(path.read_bytes()).hexdigest())
        print(tag,name,failed[0],flush=True)
    (work/'range-results.json').write_text(json.dumps(results,indent=2)+'\n')
    return results

if __name__=='__main__': verify(Path(os.environ['TMPDIR']))
