"""Compare both libraries in one filesystem namespace on every portable input."""
import hashlib
import json
import os
import subprocess
from collections import Counter
from itertools import zip_longest
from pathlib import Path

work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'locations'
tree=work/'tree'
profile=tree/'target/debug'
src=Path('oracle/corpus.rs').resolve()
os.environ['TMPDIR']=str(work)
def build(stage):
    exe=work/('corpus-'+stage)
    if stage=='stock':
        args=(work/'harvest.args').read_text().splitlines()
        args[args.index('-o')-1]=str(src)
        args[args.index('-o')+1]=str(exe)
    else:
        # Select the very rlib that the scratch test suite just ran.
        candidates=[*profile.glob('build/contract/*/out/libcontract-*.rlib'),
                    *profile.glob('deps/libcontract-*.rlib')]
        lib=max(candidates,key=lambda p:p.stat().st_mtime_ns)
        args=['--edition=2024',str(src),'-o',str(exe),'--extern','contract='+str(lib)]
        for d in [work,profile/'deps',*sorted(profile.glob('build/*/*/out'))]:
            args.extend(['-L','dependency='+str(d)])
        args.extend(['-L','native='+str(work)])
    # Use the lowering crate from the same profile and dependency graph.
    dirs=[Path(arg[11:]) for arg in args if arg.startswith("dependency=")]
    lower=[p for d in dirs for p in d.glob("libcontract_lower-*.rlib")]
    assert len(lower)==1,lower
    args.extend(['--extern','contract_lower='+str(lower[0])])
    path=work/(exe.name+'.args')
    path.write_text('\n'.join(args)+'\n')
    subprocess.run(['rustc','@'+str(path)],cwd=tree,check=True)
    return exe

def capture(stage):
    exe=build(stage)
    output=work/(exe.name+'.bin')
    with output.open('wb') as stream:
        subprocess.run([exe],cwd=tree,stdout=stream,check=True)
    return output

def frames(path):
    with path.open('rb') as stream:
        while header:=stream.readline():
            kind,n=header.split()
            data=stream.read(int(n))
            assert len(data)==int(n)
            yield kind.decode(),data

def compare():
    stock=capture('stock')
    adapted=capture('adapted')
    counts=Counter()
    misses=[]
    name=''
    reference=hashlib.sha256()
    for (field,left),(actual,right) in zip_longest(frames(stock),frames(adapted)):
        if field=='file': name=left.decode()
        counts[field]+=1
        reference.update(field.encode()+b'\0'+len(left).to_bytes(8,'little')+left)
        if field!=actual or left!=right:
            at=next((i for i,(x,y) in enumerate(zip(left,right)) if x!=y),min(len(left),len(right)))
            misses.append(dict(path=name,field=field,actual=actual,offset=at,
                               stock=left[at:at+50].hex(),adapted=right[at:at+50].hex()))
    # The portable census contains omitted dials but no conditional
    # theme. Exercise the checked tuple walk against the same stock rlib.
    extra=work/'conditional'
    extra.mkdir(exist_ok=True)
    (extra/'app.forma').write_text('forma t\n\naxes\n  mode = a | b\n\ntheme\n  ink = #111111\n    when mode=b: #202020\n')
    (extra/'app.contract').write_text('component App\n  view\n    text "Hello" color="ink"\n')
    runs=[subprocess.check_output([work/('corpus-'+s),'conditional'],cwd=tree) for s in ('stock','adapted')]
    assert b'"tuples":' in runs[0],runs[0][:220]
    assert runs[0]==runs[1], 'conditional theme differs'
    return dict(conditional_sha256=hashlib.sha256(runs[0]).hexdigest(),command='python3 oracle/corpus.py' ,counts=dict(counts),
                mismatches=misses,reference_sha256=reference.hexdigest())
if __name__=='__main__':
    result=compare()
    print(result['counts'],len(result['mismatches']),result['mismatches'][:2])
    file=Path(os.environ.get('LOC_EVIDENCE','evidence.json'))
    data=json.loads(file.read_text())
    data['corpus']=result
    file.write_text(json.dumps(data,indent=2)+'\n')
    assert result['counts']['plan']>0 and not result['mismatches']
