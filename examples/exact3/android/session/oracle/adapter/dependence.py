"""Check the installed adapter before Rust compilation, including macro entries.

The committed manifest is independent of the overlay generator. The negative
builds run the same build.rs as Cargo against one replacement at a time.
This verifies source integrity, separately from runtime traces and results.
"""
from pathlib import Path
import collections,hashlib,json,os,re,shutil,subprocess,sys

manifest=Path(__file__).with_name('entries.json')
def digest(s):return hashlib.sha256(s.encode()).hexdigest()

def bodies(text):
    # Delimit actual Rust functions and the JNI entry macros. Keep byte offsets
    # by blanking literal contents and comments before counting braces.
    masked=re.sub(r'//[^\n]*|/\*.*?\*/|"(?:[^"\\]|\\.)*"|\x27(?:\\.|[^\n\x27])\x27',
                  lambda m:' '*len(m[0]),text,flags=re.S)
    opened=[]
    ends={}
    for m in re.finditer('[{}]',masked):
        if m[0]=='{':opened.append(m.start())
        else:ends[opened.pop()]=m.start()
    assert not opened
    counts=collections.Counter()
    for m in re.finditer(r'(?:\bfn\s+|@(?:entry|session)\s+)(\w+)\b(?:\[[^\]]*\]|[^;{}\[])*\{',masked):
        name=m[1]
        counts[name]+=1
        a=m.end()-1
        b=ends[a]+1
        yield name+'#'+str(counts[name]),(a,b,text[a:b])

def inventory(root,stock):
    files={}
    controls={}
    for path in sorted(root.rglob('*.rs')):
        rel=path.relative_to(root).as_posix()
        original=(stock/rel).read_text()
        text=path.read_text()
        if original==text:continue
        before=dict(bodies(original))
        items={}
        for name,(a,b,body) in bodies(text):
            ref=before.get(name,(0,0,None))[2]
            if body==ref:continue
            items[name]=digest(body)
            controls[(rel,name)]=(a,b,ref)
        files[rel]=dict(file=digest(text),entries=items)
    return files,controls

def verify(root):
    locked=json.loads(manifest.read_text())
    for rel,rec in locked.items():
        text=(root/rel).read_text()
        if digest(text)==rec['file']:continue
        current=dict(bodies(text))
        for key,value in rec['entries'].items():
            if key not in current or digest(current[key][2])!=value:
                sys.exit('adapter mismatch '+rel+' '+key)
        sys.exit('adapter mismatch '+rel)
    return True

def check(run,work,crate,rust):
    src=crate/'src'
    entries,controls=inventory(src,rust/'android/session/src')
    assert entries==json.loads(manifest.read_text()),'installed entry inventory changed'
    assert controls
    test=work/'negative'
    shutil.copytree(src,test/'src',dirs_exist_ok=True)
    script=test/'check_build'
    run('rustc','--edition=2021',crate/'build.rs','-o',script)
    def build():
        return subprocess.run([script],cwd=test,capture_output=True,text=True)
    assert build().returncode==0
    replaced=early=0
    for (rel,name),(a,b,ref) in controls.items():
        path=test/'src'/rel
        text=(src/rel).read_text()
        # Keep the adapted computation and discard its answer. For new helper
        # functions with no old body, skip the computation entirely.
        if ref is not None:
            mutant='{ let _ = (|| '+text[a:b]+')(); '+ref+' }'
            replaced+=1
        else:
            mutant='{ return panic!("skipped adapter entry"); }'
            early+=1
        path.write_text(text[:a]+mutant+text[b:])
        failure=build()
        assert failure.returncode!=0 and 'adapter mismatch '+rel+' '+name in failure.stderr,(rel,name,failure.stderr)
        path.write_text(text)
    assert build().returncode==0
    return dict(entries=len(controls),discard_then_stock_refused=replaced,early_exit_refused=early,
                refused=replaced+early,phase='Cargo build script, before type checking')

if __name__=='__main__':verify(Path('src'))
