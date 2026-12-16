import shutil
from group_runner import rustc,run,oracle,rust,work
from tree import literal

def declarations(replay,vectors):
    src=(rust/'contract/cli/src/snapshot/activities.rs').read_text()
    expr=src[src.index('        let ts = format!'):src.index('        std::fs::write(dir.join(format!("{kind}.d.ts"')]
    ts=src[src.index('fn typescript('):src.index('pub(super) fn write(')]
    ts+='fn declaration(plan:&Plan,ty:TypesId,kind:&str,digest:&str)->String{\n'
    ts+=expr.replace('&entry.plan, state_type(&entry.plan)','plan, ty')+'ts\n}\n'
    data=(oracle/'activity_schema.rs').read_text()
    ts+='use contract::{Activity,snapshot::compile_activity};\nuse serde_json::json;\n'
    ts+=data[data.index('include!'):data.index('fn record(')]
    ts+=data[data.index('fn main()'):].replace('fn main()', 'fn artificial()').replace('record(x);','record(x,"train",None);').replace('record(&p);','record(&p,"a\\\"雪",None);')
    (work/'ts_body.rs').write_text(ts)
    shutil.copyfile(oracle/'declarations.rs',work/'declarations.rs')
    rustc('declarations','documents',deps=('exact_plan','serde_json'))
    data=run(2,'documents',['./documents'])
    vectors('declarations/documents',data)
    body='from "declarations.lsrk" import cli_activity_declarations, cli_activity_type\n'
    for i,row in enumerate(data.splitlines()):
        root,plan,raw,kind,digest,ts=row.split('\t')
        values=plan.split(',')
        n=len(ts)//2
        body+=f"""
pub fn test_cli_declaration_{i}() -> bool:
	var plan: FixedArray[u32, {len(values)}]=fixed_new()
	var stack: FixedArray[u32, 256]=fixed_new()
	var dst: FixedArray[u8, {n}]=fixed_new()
	let text={literal(bytes.fromhex(raw))}
	let kind={literal(bytes.fromhex(kind))}
	let digest=b"{digest}"
"""
        for j,x in enumerate(values):
            if x!='0': body+=f'\tplan[{j}]={x}\n'
        args=f'plan: plan.as_slice(), text:, ty: {root}, kind:, digest:, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice()'
        if i==0:
            for cap in (0,63,64,70,85,99,110,140,150,n-80,n-1):
                body+=f'\tif cli_activity_declarations({args}.take_mut({cap}))!=-1: return false\n'
            for length in (1,2,3):
                s=args.replace('stack.as_mut_slice()',f'stack.as_mut_slice().take_mut({length})')
                body+=f'\tif cli_activity_declarations({s})!=-1: return false\n'
        body+=f'\tif cli_activity_declarations({args})!={n}: return false\n'
        body+=f'\treturn dst.as_slice().eq_at(0,{literal(bytes.fromhex(ts))})\n'
    replay('declarations',body+invalid())

def invalid():
    args='plan: plan.as_slice(), text: b"a", ty: 0, edit stack: stack.as_mut_slice(), edit dst: dst.as_mut_slice()'
    body="""
pub fn test_cli_declaration_bad_plan() -> bool:
	var plan: FixedArray[u32, 22]=fixed_new()
	var stack: FixedArray[u32, 6]=fixed_new()
	var dst: FixedArray[u8, 32]=fixed_new()
"""
    init=[8,10,20,22,22,22,22,22,0,1,6,0,0,1,0,1,0,0,0,0,0,1]
    for i,x in enumerate(init):
        if x: body+=f'\tplan[{i}]={x}\n'
    body+=f'\tif cli_activity_type({args})!=17: return false\n'
    for i,x in [(0,7),(1,7),(1,21),(2,23),(3,23),(7,21),(8,2),(9,2),(10,7),(12,2),(13,2),(20,1),(21,2),(21,0)]:
        body+=f'\tplan[{i}]={x}\n\tif cli_activity_type({args})!=-2: return false\n\tplan[{i}]={init[i]}\n'
    # If name ID equals the number of names, a faulty lookup reads the
    # first two type words as offsets. Make those offsets a valid range.
    body+='\tplan[11]=6\n\tplan[20]=1\n'
    body+='\tif cli_activity_type('+args.replace('b"a"','b"abcdef"')+')!=-2: return false\n'
    # One scalar with no strings, fields or auxiliary tables.
    for i,x in enumerate([8,8,13,13,13,13,13,13,0,0,0,0,0]):
        body+=f'\tplan[{i}]={x}\n'
    short=args.replace('plan.as_slice()','plan.as_slice().take(13)')
    body+=f'\tif cli_activity_type({short})!=6: return false\n'
    # Equal sections are structurally legal. Without room for the
    # initial frame the writer cannot resolve an ID in the empty table.
    body+='\tplan[1]=13\n'
    small=short.replace('stack.as_mut_slice()','stack.as_mut_slice().take_mut(1)')
    return body+f'\tif cli_activity_type({small})!=-1: return false\n\treturn cli_activity_type({short})==-2\n'

def generated_types():
    from group_runner import evidence
    import os
    shutil.copyfile(oracle/'type_sweep.rs',work/'type_sweep.rs')
    rustc('type_sweep','type_sweep','-L','native=.','-l','static=activity_schema','-l','static=declarations',deps=('exact_plan','serde_json'))
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    n=int(run(2,'generated_types',['./type_sweep',str(limit)]))
    assert n==limit
    evidence['rungs']['2'][-1].update(cases=n*3,per_entry=n,seed=5147)
