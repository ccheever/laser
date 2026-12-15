"""One independent source edit per case. Require a real test failure."""
from pathlib import Path
import json, os, subprocess, tempfile
edits = [
    ('data.len<=1024-state.pos','data.len<1024-state.pos'),
    ('rows[4*j+1]==rows[p+1]','rows[4*j+1]!=rows[p+1]'),

    ("if found<0: return GD_NONE","if found<0: return 0"),
    ("rows[p+4]+=1\n\treport.work","rows[p+4]+=2\n\treport.work"), ("defaulted: rows[p+3]+=1","defaulted: rows[p+3]+=2"),
    ("t.code=12\n\t\treturn GD_NONE","t.code=0\n\t\treturn GD_NONE"),("if mode==2: found=p","if mode==1: found=p"),
    ("l==r and not reverse_equal","l==r and reverse_equal"),("nodes[p+1]=nodes[q+1]","nodes[p+1]=0"),
    ("pool[p+2]=0","pool[p+2]=1"), ("items[at]=seq.empty","items[at]=0"),
    ("dst.len>255","dst.len>3"),("row.kind!=2","row.kind==2"),
    ("src: b\"E0002\"","src: b\"E0003\""),("x: hi, y: lo","x: lo, y: hi"),
    ("if count: why=3","if count: why=2"), ("and word>1","and word>2"),
    ("end-marker-4","end-marker-3"),("return 0x7fc00000","return 0x7fc00001"),("return 0x7ff8000000000000","return 0x7ff8000000000001"),
    ("left-=1","left=0"), ("and (src[i]&192)!=128",""),
    ("base_validate(src)==as_u64(src.len)","base_validate(src)>=0"),
    ("digit+%48","digit+%49"), ("dst[size-1-j]=as_u8(48+n%10)","dst[size-1-j]=as_u8(48+n%9)"),
    ("dst[0]=45","dst[0]=43"), ("at:, src: part","at: 0, src: part"),
    ("v.b<<13","v.b<<12"), ("s.c=s.c^255","s.c=s.c^254"),
    ("s.tail=word>>","s.tail=word<<"), ("0x100000001b3","0x100000001b5"),
    ("digit+%87","digit+%86"),
]
controls = [
    ('answer==1 and not reverse','answer==1 and reverse'),
    ('dest[target]=target','dest[target]=i'),
    ('if kind==1 or kind==4 or kind==7:', 'if kind==1 or kind==4:'),
    ('a mixed fallback page has two backing','a mixed fallback page has one backing'),
    ('why: len+%1','why: len'),
    ('and now[q+7]==0','and now[q+7]==1'),
    ('if gd_escapes(x):','if not gd_escapes(x):'),
    ('let sci=k < -4 or k>=16','let sci=k < -5 or k>=16'),
    ('data: b"0.0"','data: b"0"'),

    ('if check and pos==prior:', 'if check and pos<prior:'),

    ('if op==6:\n\t\tlet ok=gd_end','if op==7:\n\t\tlet ok=gd_end'),
    ('count: op==2','count: op==1'),
    ('text: op==4','text: op==3'),
    ('if size>as_u64(limit-r.pos)','if size>=as_u64(limit-r.pos)'),

    ('if fault==5: r.written=3','if fault==5: r.written=2'),
    ('offsets[slot]=pos','offsets[slot]=0'),
    ('if (item>>32)!=0:', 'if (item>>32)==0:'),
    ('if (declared[i]>>32)!=0: continue','if (declared[i]>>32)==0: continue'),

    ('if present: return 3','if present: return 4'),
    ('if not ok: return 6','if not ok: return 1'),
    ('if migrated: rows[6*i+2]+=1','if migrated: rows[6*i+2]+=2'),
    ('if not changed: any=true','if not changed: any=false'),

    ('marked=gd_match(src: marker, pat: GD_DESCRIBED, at: 0)','marked=true'),

    ('if i!=0: at=gd_copy(edit dst:, at:, src: b".")','if i!=0: at=gd_copy(edit dst:, at:, src: b"/")'),
    ('if left[i]!=right[i]: return depth','if left[i]==right[i]: return depth'),
    ('mag=sign-(value-sign)','mag=sign-(value-sign)-1'),
    ('placed[y+2]=start+(work[x+2]-at)','placed[y+2]=start+(work[x+2]-at)+1'),

    ("if mode==2:\n\t\t\t\t\t\tsp=gd_conv_frame","if mode==99:\n\t\t\t\t\t\tsp=gd_conv_frame"),
    ("placed[p+1]=met","placed[p+1]=0"),
    ("if n>holes: bare=n-holes","if n>holes: bare=n"),
    ("if charge>budget or need>as_u64(rest)","if need>as_u64(rest)"),
    ("if b<=prev: ordered=false","if b<=prev: ordered=true"),
    ("rows[p+2+i]!=fields[i]", "rows[p+2+i]==fields[i]"),
    ("ends[i]=r.pos", "ends[i]=0"),
    (" was saved without field tag ", " was saved with field tag "),

    ("end: p, tag:)!=GD_NONE", "end: p, tag:)==GD_NONE"),
    ("depth>=GD_NESTING","depth>GD_NESTING"),
    ("if least==0: n=0","if least==0: n=1"),
    ("if r.fault!=3: r.absolute=offset","if r.fault==3: r.absolute=offset"),
    ("if fault!=2 and end!=18446744073709551615","if fault==2 and end!=18446744073709551615"),
    ("if required and r.fault!=4","if required and r.fault==4"),
    ("if fault==1:\n", "if fault==99:\n"),
    ("if not step.keep: return pos","if not step.keep: return GD_NONE"),
    ("if arrivals[2*i+2]==key: continue","if arrivals[2*i+2]!=key: continue"),
    ("storage!=18","storage==18"),("if n>cap:\n\t\tlet bad=gd_error(edit r:, code: 6, at: cap, why: n)\n\t\treturn 0", "if n==cap:\n\t\tlet bad=gd_error(edit r:, code: 6, at: cap, why: n)\n\t\treturn 0"),
    ("if i==index:", "if i>index:"),
    ("let id=gd_record_id(nodes: old, p: parent)", "let id: u64=1"),
    ("					owner=gd_record_id(nodes: old, p: up)", "					owner=0"),
    ("if gd_retired(retired:, node: target, tag:):", "if gd_retired(retired:, node: q, tag:):"),
]
d=Path(os.environ["S"])
# The earlier private tests use only the prefix through migration.
source=(d/'gd.lsrk').read_text()
private=source.split('// Preorder nodes,')[0]+''.join(p.read_text() for p in sorted(Path('tests').glob('*.lsrk')) if p.name!='slots.lsrk')
replay=source+(d/'controls.lsrk').read_text()
cases=[(replay,*pair) for pair in controls]+[(private,*pair) for pair in edits]
full=(d/'private.lsrk').read_text()+(d/'controls.lsrk').read_text()
regressions=json.loads(Path('oracle/regressions.json').read_text())
cases.extend((full,*pair) for pair in regressions)
for src,before,after in cases:
    assert src.count(before)==1,before

from graph import focus

def check(case):
    src,before,after=case
    with tempfile.TemporaryDirectory(dir=d) as tmp:
        path=Path(tmp)/'mut.lsrk'
        path.write_text(focus(src,before).replace(before,after))
        p=subprocess.run([os.environ['LASER'],'test',str(path),'--target=native64'],capture_output=True,text=True)
        msg=p.stdout+p.stderr
        if not p.returncode or 'FAIL test_gd_' not in msg:
            raise AssertionError((before,msg))
        return 'refused '+repr(before)+' '+msg[:350]

# No concurrent Cargo or verification phase. Each worker runs one build.
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(max_workers=2) as pool:
    for result in pool.map(check,cases):
        print(result,flush=True)
