"""Single-site changes, each exercised by an independent test."""
from pathlib import Path
import re
s=Path('suite.lsrk').read_text()
# Clone only the functions on the path from each selected test to its
# mutation. Constant references are part of that path.
parts=re.split(r'(?=^(?:pub )?(?:fn|record|sum|const) \w+)',s,flags=re.M)
defs={re.match(r'(?:pub )?\w+ (\w+)',p)[1]:p.replace('@export_abi','') for p in parts[1:]}
refs={k:set(re.findall(r'\b\w+\b',v))&defs.keys()-{k} for k,v in defs.items()}
def test_for(text):
    for k,v in defs.items():
        if re.fullmatch(r'test_cs_fmt_layout_\d+',k) and text in bytes.fromhex(re.search('src: b"([^"]*)"',v)[1].replace('\\x','')).decode():return k
    raise ValueError(text)
faults=[
 ('cs_fmt_byte','if x==at:', 'if x!=at:','origin'),
 ('cs_fmt_mark','if n>=marks.len/2:', 'if n>marks.len/2:', 'invalid'),
 ('cs_fmt_tokens','b"&&"','b"||"','tokens'),
 ('cs_fmt_decl','b"type "', 'b"kind "', 'blocks'),
 ('cs_fmt_header','b"when env.reducedMotion:"','b"when env.motion:"','blocks'),
 ('cs_fmt_resume','if op==10: return 21','if op==10: return 20','modes'),
 ('cs_fmt_float','a<=0x7ff0000000000000','a<0x7ff0000000000000','float'),
 ('cs_semantic_eq','if kind==2: continue','if kind==7: continue','layout'),
 ('cs_fmt_render','src: b"\\n"','src: b" "','layout'),
 ('cs_fmt_gap','if b==61 and','if b==62 and',test_for('input min=')),
 ('cs_fmt_wrap','if not component and j==0:', 'if not component and j==1:',test_for('A long placeholder')),
 ('cs_fmt_paren','if last!=0:', 'if last==0:',test_for('role="heading"')),
 ('cs_fmt_step','if tag==21 and','if tag==20 and',test_for('clock + 16 real')),
 ('cs_fmt_route','indent+1','indent+2',test_for('minPane=180')),
 ('cs_fmt_type','if tag==4 or tag==5:', 'if tag==5:',test_for('values: number[]')),
]
# Select the one or fewest independent tests needed for each fault.
def candidates(which):
    if which in defs:return [which]
    return [k for k in defs if k.startswith('test_cs_fmt_'+which)]
with open('fault.lsrk','w') as out:
    for k,v in defs.items():
        if not k.startswith('test_cs_') and k!='cs_fmt_suite':print(v,file=out)
    for z,(origin,old,new,which) in enumerate(faults):
        assert old in defs[origin],origin
        need={origin}
        while True:
            more={k for k,r in refs.items() if r&need}
            if more<=need:break
            need.update(more)
        roots=[k for k in candidates(which) if k in need]
        if which=='origin':roots=roots[11:14]
        if which=='layout':roots=[k for k in roots if k.split('_')[-1].isdigit()][:2]
        if which=='tokens':roots=roots[:2]
        if which=='blocks':roots=roots[1:5]
        assert roots,(origin,which)
        used=set(roots)
        while True:
            more=set().union(*(refs[k] for k in used))&need
            if more<=used:break
            used.update(more)
        assert origin in used
        for k,v in defs.items():
            if k not in used:continue
            if k==origin:v=v.replace(old,new)
            print(re.sub(r'\b\w+\b',lambda m:'cs_fault_'+str(z)+'_'+m[0] if m[0] in used else m[0],v),file=out)
        print('pub fn test_cs_fault_'+str(z)+'() -> bool:\n  return '+' and '.join(f'cs_fault_{z}_{k}()' for k in roots),file=out)
Path("seeds.txt").write_text(''.join(f'{name} {old} -> {new}\n' for name,old,new,_ in faults))
