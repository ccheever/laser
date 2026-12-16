"""Re-run just the surviving seed-1 kmutate edits against the expanded probes."""
import os,random,runpy,shutil,subprocess,sys,tempfile
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

faults=runpy.run_path(shutil.which('kmutate'))['faults']
def cases(report):
    name=report.stem+'.lsrk'
    src=Path(name).read_text()
    original=faults(src)
    rng=random.Random(1)
    edits=[]
    for group in (1,2,3):
        part=[f for f in original if f[0]==group]
        rng.shuffle(part)
        edits.extend(part)
    rows=report.read_text().splitlines()[1:]
    selected=sorted(edits[:40],key=lambda f:src.count('\n',0,f[1]))
    assert len(rows)==len(selected)
    for row,(kind,start,end,rep) in zip(rows,selected):
        line=src.count('\n',0,start)+1
        col=start-src.rfind('\n',0,start)
        fields=row.split('\t',7)
        assert fields[:5]==[name,str(line),str(kind),src[start:end].strip(),rep.strip() or '(removed)'],row
        assert fields[-1]==src.splitlines()[line-1].strip()
        assert fields[5]!='timeout'
        if fields[5]=='SURVIVED':
            yield [name,str(line),str(col),*fields[3:5]],src[:start]+rep+src[end:]

def test(item):
    fields,src=item
    name=fields[0]
    with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
        copy=Path(tmp)/'fx'
        shutil.copytree('.',copy,symlinks=True)
        if src is not None: (copy/name).write_text(src)
        result=subprocess.run([sys.executable,'oracle/sweep.py'],cwd=copy,
            env=dict(os.environ,TMPDIR=tmp,FX_FILE=name,PYTHONDONTWRITEBYTECODE='1'),
            capture_output=True,timeout=600)
        if src is None or b'TimeoutExpired' in result.stderr:
            assert not result.returncode,result.stderr
        return '\t'.join(fields+['refused' if result.returncode else 'SURVIVED'])

reports=list(map(Path,sys.argv[1:])) or sorted(Path('oracle/sweeps').glob('*.tsv'))
items=[item for report in reports for item in cases(report)]
for n in sorted({i[0][0] if i[0][0] in ('owner.lsrk','table_row.lsrk','reading.lsrk') else 'portable' for i in items}):
    test(([n],None))
print('file\tline\tcolumn\twas\tbecame\tresult',flush=True)
with ThreadPoolExecutor(max_workers=int(os.environ.get('FX_JOBS','1'))) as pool:
    for row in pool.map(test,items): print(row,flush=True)
