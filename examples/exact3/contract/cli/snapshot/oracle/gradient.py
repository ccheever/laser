import re,shutil,json,os
from group_runner import work,oracle,rust,run,rustc,evidence
from tree import literal

def gradient(build,replay,vectors):
    build('gradient')
    path=rust/'contract/cli/src/snapshot'
    src=(path/'values.rs').read_text()
    (work/'gradient_original.rs').write_text(src[src.index('fn increasing('):src.index('fn gradient(')])
    literals=re.findall(r'background-image="([^"]*gradient\([^"]+)"',(path/'tests.rs').read_text())
    assert len(literals)>5
    (work/'gradient_inputs.rs').write_text(json.dumps(literals))
    shutil.copyfile(oracle/'adapter/gradient.rs',work/'gradient_adapter.rs')
    shutil.copyfile(oracle/'gradient.rs',work/'gradient.rs')
    rustc('gradient','ramps','-L','native=.','-l','static=gradient',deps=('exact_kernel_style',))
    data=run(2,'ramps',['./ramps'])
    vectors('gradient/positions',data)
    body='from "gradient.lsrk" import cli_snapshot_increasing, cli_snapshot_interpolate, CliSnapshotPosition\n'
    body+="""
pub fn test_cli_rounding_stall() -> bool:
	let a=CliSnapshotPosition(fraction: 0.0, pixels: 1.0)
	let b=CliSnapshotPosition(fraction: 0.0, pixels: f32_to_f64(f32_from_bits(1065353217)))
	var prior=a
	if cli_snapshot_interpolate(anchor: a, limit: b, numerator: 1, denominator: 2147483648, edit prior:): return false
	if f64_to_bits(prior.pixels)!=4607182418800017408: return false
	if not cli_snapshot_interpolate(anchor: a, limit: b, numerator: 1, denominator: 2, edit prior:): return false
	return f64_to_bits(prior.pixels)==4607182419068452864
"""
    for i,row in enumerate(data.splitlines()+['\t\tfalse','0\t0\ttrue','3\t0\tfalse','03\t0,0\tfalse','01\t0\tfalse','12\t1065353216,0\tfalse','22\t0,0\ttrue','1221\t1065353216,0,0,1065353216\tfalse','01\t1065353216,1065353216\tfalse']):
        units,raw,want=row.split('\t')
        xs=raw.split(',') if raw else []
        body+=f'pub fn test_cli_stop_{i}() -> bool:\n\tvar bits: FixedArray[u32, {max(1,len(xs))}]=fixed_new()\n'
        for j,x in enumerate(xs):
            body+=f'\tbits[{j}]={x}\n'
        body+=f'\treturn cli_snapshot_increasing(units: {literal(bytes(map(int,units)))}, bits: bits.as_slice().take({len(xs)}))=={want}\n'
    replay('gradient',body)
    limit=int(os.getenv('SNAPSHOT_ITERATE','1000000'))
    n=int(run(2,'generated_ramps',['./ramps',str(limit)]))
    assert n==limit
    evidence['rungs']['2'][-1].update(cases=n,seed=4567)
