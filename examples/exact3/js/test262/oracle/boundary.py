"""Build-time integrity gate for the *installed* shim, including helper bodies.

Rust and K agree on the answer, so an output comparison cannot detect
a restored Rust implementation. Freeze the reviewed projection separately
from the runtime omission tests. Build each modified overlay with Cargo
and require the specific pre-compilation diagnostic.
"""
from hashlib import sha256
import json, os, re, subprocess, sys
from pathlib import Path

HERE=Path(__file__).resolve().parent
LOCK=HERE/'adapter-sources.json'
REFUSED='unaudited Test262 projection'

def snapshot(src):
    return {p.relative_to(src).as_posix():sha256(p.read_bytes()).hexdigest()
            for p in sorted(src.rglob('*.rs'))}

def verify(src):
    got=snapshot(src)
    expected=json.loads(LOCK.read_text())
    if got!=expected:
        changed=[p for p in sorted(got.keys() | expected.keys()) if got.get(p)!=expected.get(p)]
        raise SystemExit(REFUSED+' '+','.join(changed))

# This scanner is for enumerating probes only. The gate covers all bytes.
HIDE=re.compile(r'//[^\n]*|/\*[\s\S]*?\*/|r(#+)"[\s\S]*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\\n])\'' ,re.S)
FN=re.compile(r'(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?fn\s+(\w+)\b(?:[^{;\[]|\[[^\]]*\])*\{')

def functions(source):
    masked=HIDE.sub(lambda m:re.sub('[^\n]',' ',m[0]),source)
    counts={}
    for m in FN.finditer(masked):
        depth=1
        for i in range(m.end(),len(masked)):
            if masked[i]=='{': depth+=1
            if masked[i]=='}': depth-=1
            if not depth: break
        assert depth==0,m[1]
        n=counts[m[1]]=counts.get(m[1],0)+1
        yield (m[1],n),(m.start(),m.end(),i+1)

def probes(clean,src):
    for path in sorted(src.rglob('*.rs')):
        rel=path.relative_to(src)
        before=(clean/rel).read_text()
        after=path.read_text()
        original=dict(functions(before))
        for key,(start,body,end) in functions(after):
            name=f'{rel}::{key[0]}#{key[1]}'
            if key in original:
                a,b,c=original[key]
                if before[a:c]==after[start:end]: continue
                # The build must reject this on provenance before rustc
                # even considers the imports needed by the old body.
                text=before[a:c]
                if rel.parent==Path('.'):
                    text=before[a:b]+'\nlet _ = crate::ffi::t262_passed(0);\n'+before[b:c]
                kind='restore'
            else:
                # Adapter-only helpers have no Rust counterpart to restore.
                text=after[start:body]+' unreachable!() }'
                kind='skip'
            yield name,kind,path,after[:start]+text+after[end:]

def controls(root,clean):
    src=root/'src'
    verify(src)
    refused={'restore':[],'skip':[]}
    args=['cargo','build','--release','--offline','--locked','--lib']
    for name,kind,path,variant in probes(clean,src):
        saved=path.read_bytes()
        try:
            path.write_text(variant)
            result=subprocess.run(args,cwd=root,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,
                                  timeout=120,text=True)
            if result.returncode==0 or REFUSED+' '+path.relative_to(src).as_posix() not in result.stdout:
                raise RuntimeError((name,result.returncode,result.stdout[-800:]))
            refused[kind].append(name)
        finally:
            path.write_bytes(saved)
    verify(src)
    assert all(refused.values())
    return dict(command=' '.join(args),refused=refused,entries=sum(map(len,refused.values())))

if __name__=='__main__':
    verify(Path('src'))
