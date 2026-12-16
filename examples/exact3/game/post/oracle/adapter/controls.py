"""Fail the adapter build at source validation, before compiling the crate.

Equality of output cannot distinguish a Rust fallback from a correct K
answer. Pin the reviewed production sources independently of overlay.py.
For each replaced Rust entry run both source substitutions against the
same admission check as a normal build. Never edit a test or the oracle.
"""
import hashlib,json,os,re,sys
from collections import defaultdict
from pathlib import Path

work=Path(os.environ['W'])
src=work/'tree/game/post/src'
stock=Path(os.environ['RUST_TREE'])/'game/post/src'
seal=Path('oracle/adapter/reviewed.json')
files=sorted(p.name for p in stock.glob('*.rs') if p.name!='tests.rs')
def digest(s):
    return hashlib.sha256(s.encode()).hexdigest()
def functions(s):
    # All production functions are free or impl functions. Ignore fn inside
    # raw WGSL, including declarations in the original shader_stage string.
    masked=re.sub(r'r#".*?"#|"(?:\\.|[^"\\])*"|//[^\n]*',
                  lambda m:re.sub(r'[^\n]',' ',m[0]),s,flags=re.S)
    counts=defaultdict(int)
    for m in re.finditer(r'(?m)^[ \t]*(?:pub(?:\(\w+\))?\s+)?(?:const\s+)?fn\s+(\w+)\b',masked):
        name=m[1]
        i=masked.find('{',m.end())
        if i<0 or re.search(r'\)\s*;',masked[m.end():i]): continue
        level=0
        for brace in re.finditer('[{}]',masked[i:]):
            level+=1 if brace[0]=='{' else -1
            if not level: break
        assert not level,name
        j=i+brace.start()
        counts[name]+=1
        yield (name,counts[name]),(i+1,j)
def inventory(file):
    before=(stock/file).read_text()
    after=(src/file).read_text()
    old=dict(functions(before))
    for (name,n),(i,j) in functions(after):
        # Native::default belongs only to the bridge.
        if file=='lib.rs' and name=='default': n-=1
        if (name,n) not in old: continue
        a,b=old[name,n]
        if after[i:j].strip()==before[a:b].strip(): continue
        yield f'{file}:{name}:{n}',i,j,before[a:b]
def manifest():
    return {f:dict(sha256=digest((src/f).read_text()),entries=[key for key,*_ in inventory(f)]) for f in files}
if sys.argv[1:] == ['review']:
    seal.write_text(json.dumps(manifest(),indent=2)+'\n')
    sys.exit()
reviewed=json.loads(seal.read_text())
def admit(f,text):
    if digest(text)!=reviewed[f]['sha256']:
        raise ValueError('unreviewed adapter body in '+f)
assert files==sorted(reviewed)
refused=[]
for f in files:
    text=(src/f).read_text()
    admit(f,text)
    entries=list(inventory(f))
    assert [key for key,*_ in entries]==reviewed[f]['entries']
    for key,i,j,rust in entries:
        for kind,body in [('skip',rust),('discard',text[i:j]+'\n'+rust)]:
            try:
                admit(f,text[:i]+body+text[j:])
            except ValueError:
                refused.append([key,kind])
            else:
                raise AssertionError((key,kind))
assert refused
(work/'substitutions.json').write_text(json.dumps(refused,indent=2)+'\n')
print(len(refused),'refused adapter source substitutions')
