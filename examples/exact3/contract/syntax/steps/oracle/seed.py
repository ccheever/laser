"""One independent fault per Step variant and per public diagnostic ID."""
from traces import unique,lit,Path,struct
import re,sys
faults={}
for h,p,d in unique():
    if h[3]:
        faults.setdefault(h[3],d)
    for kind,tag,_,_ in struct.iter_unpack('<4I',p[5]):
        if kind==163:faults.setdefault(tag+1,d)
assert sorted(faults)==list(range(1,48))+list(range(501,511))
if len(sys.argv)>1:
    log=Path('seed.log').read_text()
    failed={int(n) for n in re.findall(r'FAIL test_cs_steps_seed_(\d+):',log)}
    assert failed==faults.keys(),(faults.keys()-failed,log[:500])
    print(len(failed),'independent row and diagnostic mutations refused')
    sys.exit(0)
s=Path('joined.lsrk').read_text()
s=s.replace('record CsSteps:', 'record CsSteps:\n  fault: u32')
s=s.replace('CsSteps(tree: t,','CsSteps(fault: op/10, tree: t,')
before,entry=s.split("fn cs_st_parse(",1)
# The ABI carries the selector in the upper decimal digits. The named
# wrappers normally choose a constant operation, so forward the selector
# through them too. A missing injection must fail the negative control.
for op,name in enumerate(("step","test_decl","font_decl","sound_decl")):
    wrapper=f"cs_p_{name}("
    assert entry.count(wrapper)==2
    entry=entry.replace("fn "+wrapper,"fn "+wrapper+"seed: u32, ")
    entry=entry.replace("r="+wrapper,"r="+wrapper+"seed: op/10, ")
    plain=f"op: {op}, context:"
    assert entry.count(plain)==1
    entry=entry.replace(plain,f"op: seed*10+{op}, context:")
s=before+"fn cs_st_parse("+entry.replace("if op==","if op%10==")
s=s.replace('  s.code=code\n  s.idx=idx','  s.code=code\n  if s.fault==code: s.code=599\n  s.idx=idx')
s=s.replace('  let id=cs_tree_put(edit t:, edit rows:, edit cells:, ranges:, edges:, kinds:, kind:, tag:, payload:)', '''  var variant=tag
  if kind==163 and tag+1==s.fault: variant=(tag+1)%47
  let id=cs_tree_put(edit t:, edit rows:, edit cells:, ranges:, edges:, kinds:, kind:, tag: variant, payload:)''')
Path('seeded.lsrk').write_text(s)
for n,d in sorted(faults.items()):
    op,=struct.unpack_from('<I',d)
    print(f'pub fn test_cs_steps_seed_{n}() -> bool:')
    print('  return cs_st_replay('+lit(struct.pack('<I',op+n*10)+d[4:])+')')
