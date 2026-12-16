"""Reassemble a mutated source, then exercise the native ABI on the oracle bytes."""
from pathlib import Path
import subprocess as sp
import os,json

def assemble():
    imports=[]
    body=[]
    for name in Path('order').read_text().split():
        for line in Path(name+'.lsrk').read_text().splitlines():
            (imports if line.startswith('from ') else body).append(line)
        body.append('')
    Path('entries.lsrk').write_text('\n'.join(imports+body))

def native():
    assemble()
    sp.run([os.environ['LASER'],'build','entries.lsrk','--release','--lean',
            '--symbol-prefix','cli_mf_','--emit-abi','abi','--static-lib','libentries.a'],check=True)
    sp.run(['rustc','--edition=2024','-O','compare.rs','-Lnative=.','-lstatic=entries','-o','compare'],check=True)
    sp.run(['./compare'],check=True)

def frames(path):
    with open('frames','wb') as out:
        for line in path.read_text().rstrip('\n').split('\n'):
            op,s,answer=line.split('\t')
            op,a,c=op.split(":")
            payload=s.encode()
            expected=json.loads(answer).encode()
            for word in (int(op), len(payload), len(expected), len(a.encode()), len(c.encode())):
                out.write(word.to_bytes(4,'little'))
            out.write(a.encode()+c.encode()+payload+expected)

if __name__=='__main__':
    native()
