"""Run private publication invariants without exporting them to consumers."""
import csv,os,tempfile
from pathlib import Path
from shared_gate import LASER,publish,run
import ctypes as c

def guards(d,row=None):
    src=(d/'markdown.lsrk').read_text()
    if row:
        lines=src.splitlines(keepends=True)
        i,j=int(row['line'])-1,int(row['column'])-1
        assert lines[i][j:].startswith(row['was'])
        lines[i]=lines[i][:j]+row['became']+lines[i][j+len(row['was']):]
        src=''.join(lines)
    unit=d/'guard.lsrk'
    unit.write_text(src+'\n'+Path('oracle/shared_guards.lsrk').read_text())
    run(LASER,'build',unit,'--target=native64','--release','--lean','--emit-abi',d)
    run('clang','-std=c11','-shared','-fPIC','-ffp-contract=off',d/'guard.c',d/'markdown_core.c','-o',d/'guard.so')
    out=c.c_uint32(99)
    if c.CDLL(str(d/'guard.so')).laser_md_client_guards(c.byref(out)):
        raise ValueError('guard trapped')
    return out.value

if __name__=='__main__':
    with open('oracle/shared-mutations.tsv') as f:
        rows=list(csv.DictReader(f,delimiter='\t'))
    for row in [None]+[r for r in rows if r['resolution']!='-']:
        with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
            d=Path(tmp)
            publish(d)
            status=guards(d,row)
            print('line',row['line'] if row else 'original','guard',status,flush=True)
            if status!=(int(row['resolution']) if row else 0):
                raise ValueError(row,status)
