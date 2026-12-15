"""Each change has to fail an actual test on the joined implementation."""
from pathlib import Path
import os,subprocess
original=Path("syntax.lsrk").read_text()
tests=Path("cases.lsrk").read_text()[len(original):]
cases=[
    (r'px\x00ms',r'zz\x00ms','unit_suffixes'),
    ('rt.kind=CS_BOM','rt.kind=CS_ERROR','raw'),
    ('if b==34: quoted=false','if b==34: quoted=true','template'),
    ('if valid==as_u64(src.len): return CS_NONE','if valid!=0: return CS_NONE','raw_retry'),
    ('if idx>=raw.len/5: return false','if idx+1>=raw.len/5: return false','raw_retry'),
    ('if pos==0 or src[pos-1]>=128','if pos<=5 or src[pos-1]>=128','tables'),
]
for index,(old,new,expected) in enumerate(cases):
    assert original.count(old)==1,old
    path=Path(f"seed{index}.lsrk")
    path.write_text(original.replace(old,new)+tests)
    run=subprocess.run([os.environ['LASER'],'test',str(path)],capture_output=True,text=True)
    log=run.stdout+run.stderr
    path.with_suffix('.log').write_text(log)
    if run.returncode==0 or f'FAIL test_cs_{expected}:' not in log:
        raise SystemExit(f"{old} survived or failed for another reason\n{log}")
    print(f"seed {index} rejected by test_cs_{expected}")
