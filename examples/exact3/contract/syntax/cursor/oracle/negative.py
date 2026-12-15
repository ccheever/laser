"""A mutation is caught only if the intended K assertion fails."""
import os,subprocess
from pathlib import Path

tests=Path('cursor_tests.lsrk').read_text()
seeds=[
    ('reserved','b"when\\x00if','b"wHen\\x00if','reserved'),
    ('mark','if raw<mark:','if raw<=mark:','credit'),
    ('capacity','if p.cst>=events.len/4:', 'if p.cst>=events.len/3:', 'credit'),
    ('discard','p.opt_seq=saved.opt_seq','p.opt_seq=saved.opt_seq+1','credit'),
    ('hidden','word: b"from"): break','word: b"form"): break','hidden'),
    ('order','return order[i+3]>order[j+3]','return order[i+3]<order[j+3]','crossing'),
    ('duplicate','order[prev+2]==kind: continue','order[prev+2]!=kind: continue','crossing'),
    ('overlap','or end>nodes[parent*9+2]: continue','or end>nodes[2]: continue','crossing'),
    ('address','pos<4: return CS_NONE','pos<5: return CS_NONE','crossing'),
    ('leaf','if kind==CS_UNIT: k=29','if kind==CS_UNIT: k=37','green'),
    ('unclosed','let opens=depth','let opens: u32=0','green'),
    ('balance','cs_cst_closed(src[hi-1])!=expected','cs_cst_closed(src[hi-1])==expected','green'),
    ('at','offset>nodes[id*9+4]','offset>=nodes[id*9+4]','green'),
]
for name,old,new,test in seeds:
    assert tests.count(old)==1,old
    source=tests.replace(old,new)
    if test!='green':
        source=source.split('fn cs_verify_tree(')[0]
    else:
        source=source.split('const CS_TREES_2:')[0]
    path=Path(f"change_{name}.lsrk")
    path.write_text(source)
    outcome=subprocess.run([os.environ['LASER'],'test',str(path)],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    path.with_suffix('.log').write_text(outcome.stdout)
    prefix='test_cs_cursor_' if test in ['credit','hidden','reserved'] else 'test_cs_cst_' if test=='crossing' else 'test_cs_'
    if outcome.returncode==0 or "FAIL "+prefix+test not in outcome.stdout:
        raise SystemExit(f"{name} survived or failed unexpectedly\n{outcome.stdout[-550:]}")
    print(name,"rejected",flush=True)
