"""Reseed independent audit faults against the committed replay."""
import os,subprocess
from pathlib import Path
w=Path(os.environ["CC_WORK"])
faults={
    "A1":("(k==2 and b!=a)","(k==1 and b!=a)","judge15"),
    "A2":("i==1 or i==2 or i==6","i==1 or i==2","guard"),
    "A3":("if tag==0 and notes: v=f64_from_bits(r[at+1])","if tag==0 and notes: v=f64_from_bits(r[at])","law_output"),
    "A4":("r.len-pos<6","r.len-pos<5","guard"),
    "A5":("if mode<=8: return 2","if mode<=9: return 2","anchors"),
    "A6":("cc_size(cc_base(law: each, i:))","cc_size(cc_base(law:, i:))","judge25"),
    "A7":("if kind==0: each=law","if kind!=0: each=law","judge25"),
    "A8":('base_compare(a: arg, b: b"baseline")!=0','base_compare(a: arg, b: b"baseline")>0',"launch_core"),
    # Release subtraction now deliberately wraps. Reintroduce the old trap.
    "M6":("after)-%as_i64(before)", "after)-as_i64(before)", "delta_wrap"),
    "M2":("(at>n or n==0xffffffff)", "at>n", "max_insert"),
    "M11":("each!=2 and r[p+1]!=0", "each==0 and r[p+1]!=0", "audit_per_node"),
    "M13":("pos!=r.len: return EC_SHORT", "pos>r.len: return EC_SHORT", "audit_floor"),
    "M14":("not (x>1.0): return 1.0", "x<=1.0: return 1.0", "audit_floor"),
    "M15":("not (x>4.0): return 4.0", "x<=4.0: return 4.0", "audit_floor"),
    "notes_layout_body":('s: b"ogls1!dasz!yagbscOLPO"', 's: b"ogls1!dasz!yagbstOLPO"', "requests3"),
}
import re
s=(w/"replay.lsrk").read_text()
s=re.sub(r'(?m)^@export_abi\n','',s)
items={}
for part in re.split(r'(?m)(?=^(?:pub )?(?:fn|const|record|sum) )',s):
    m=re.match(r'(?:pub )?\w+ (\w+)',part)
    if m: items[m[1]]=part
for label,(before,after,test) in faults.items():
    wanted={"test_cc_"+test}
    done=set()
    while wanted-done:
        name=(wanted-done).pop()
        done.add(name)
        wanted.update(set(re.findall(r'\b\w+\b',items[name]))&items.keys())
    code='\n'.join(part for name,part in items.items() if name in wanted)
    assert code.count(before)==1,label
    path=w/f"mutant_{label}.lsrk"
    path.write_text(code.replace(before,after))
    p=subprocess.run([os.environ['LASER'],'test',path],text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    (w/f"{label}.log").write_text(p.stdout)
    assert p.returncode!=0 and f"FAIL test_cc_{test}:" in p.stdout, (label,p.stdout[-1200:])
    print(label,"refused by",test,flush=True)
