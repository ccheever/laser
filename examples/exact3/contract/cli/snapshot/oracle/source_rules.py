from group_runner import work,rust,repo,oracle,rustc,run,evidence
import shutil,os
from tree import literal

def source_rules(build,replay,vectors):
    src=rust/'contract/cli/src'
    plan=repo.parent/'vendor/plan/entry.lsrk'
    assert plan.read_bytes()==(repo.parents[2]/'plan/entry.lsrk').read_bytes()
    shutil.copyfile(plan,work/'plan_entry.lsrk')
    build('source_rules')
    m=(src/'sources/members.rs').read_text()
    w=(src/'manifest/widgets.rs').read_text()
    (work/'rules_body.rs').write_text(m[m.index('pub(crate) fn standalone_members('):]+w[w.index('fn swift_label('):w.index('fn configuration(')])
    shutil.copyfile(oracle/'source_rules.rs',work/'source_rules.rs')
    rustc('source_rules','rules','-L','native=.','-l','static=source_rules',deps=('serde_json','exact_plan'))
    data=run(2,'manifest_rules',['./rules'])
    vectors('source_rules/answers',data)
    body='from "source_rules.lsrk" import cli_snapshot_identifier, cli_snapshot_label, cli_snapshot_recommendations, cli_snapshot_members, cli_member_capacity\n'
    lit=lambda x: literal(bytes.fromhex(x)) if x!='-' else 'b""'
    for i,line in enumerate(data.splitlines()):
        kind,*v=line.split('\t')
        body+=f'pub fn test_cli_source_rule_{i}() -> bool:\n'
        if kind=='text':
            s,l,n=v
            body+=f'\tlet s={lit(s)}\n\treturn cli_snapshot_label(s)=={l} and cli_snapshot_identifier(s)=={n}\n'
        elif kind=='watch':
            w,f,y=v
            a=f.split(',') if f else []
            body+=f'\tvar sizes: FixedArray[u64, {max(1,len(a))}]=fixed_new()\n'
            for j,x in enumerate(a): body+=f'\tsizes[{j}]={x}\n'
            body+=f'\treturn cli_snapshot_recommendations(watch: {w}, sizes: sizes.as_slice().take({len(a)}))=={y}\n'
        else:
            p,n,want,span=v
            length=len(want)//2
            body+=f"""
	var pos: FixedArray[u32, 4]=fixed_new()
	pos[0]=4294967295
	pos[2]={4294967295 if p=='-' else 0}
	pos[3]={len(p)//2}
	var origin: FixedArray[u32, 1]=fixed_new()
	var dst: FixedArray[u8, {max(1,length)}]=fixed_new()
"""
            args=f'offsets: pos.as_slice(), strings: {lit(p)}, block: {str(n!="-").lower()}, name: {lit(n)}, edit origin: origin.as_mut_slice(), edit dst: dst.as_mut_slice()'
            if length:
                body+=f'\tif cli_snapshot_members({args}.take_mut({length-1}))!=-1 or origin[0]!=0: return false\n'
            body+=f'\tif cli_snapshot_members({args})!={length}: return false\n\treturn origin[0]=={span} and dst.as_slice().eq_at(0,{lit(want)})\n'
    body+="""
pub fn test_cli_source_rule_malformed() -> bool:
	if cli_member_capacity(n: 4294967296, capacity: 4294967295)!=-3: return false
	if cli_member_capacity(n: 4294967295, capacity: 4294967295)!=0: return false
	if cli_member_capacity(n: 4294967295, capacity: 4294967294)!=-1: return false
	var off: FixedArray[u32, 2]=fixed_new()
	var origin: FixedArray[u32, 1]=fixed_new()
	var dst: FixedArray[u8, 160]=fixed_new()
"""
    args='offsets: off.as_slice(), strings: b"\\xff", block: false, name: b"", edit origin: origin.as_mut_slice(), edit dst: dst.as_mut_slice()'
    for edit,sub,answer in [('',('origin.as_mut_slice()','origin.as_mut_slice().take_mut(0)'),-1),('',('off.as_slice()','off.as_slice().take(1)'),-2),('off[0]=1',None,-2),('off[1]=2',None,-2),('off[0]=0\n\toff[1]=1',None,-2)]:
        if edit: body+='\t'+edit+'\n'
        body+='\tif cli_snapshot_members('+(args.replace(*sub) if sub else args)+f')!={answer}: return false\n'
    replay('source_rules',body+'\treturn true\n')
    limit=1000000 if 'SNAPSHOT_ITERATE' not in os.environ else int(os.environ['SNAPSHOT_ITERATE'])
    n=int(run(2,'generated_rules',['./rules',str(limit)]))
    assert n==limit
    evidence['rungs']['2'][-1].update(cases=n*4,per_entry=n,seed=0x9d4d34a9)
