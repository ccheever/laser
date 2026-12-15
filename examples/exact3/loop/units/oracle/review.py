from pathlib import Path
import json
import struct
from budget import encode
from command import item
import fixture


def reference(tree):
    text=(tree/'loop/src/units/table_checks.rs').read_text()
    fn=item(text,'violations').replace('fn violations(root: &Path, units: &Units, unit: &Unit)',
                                      'pub(super) fn run(unit:&Unit, command:Result<(),String>)')
    fn=fn.replace('check_command(root, units, unit)','command')
    constants=text[text.index('const MAX_MEASURED_MS'):text.index('const WORKSPACE_CONTROLS')]
    return ('mod lo_review_stock {\nuse super::Unit;\n'+constants+item(text,'literal')+
            item(text,'words')+item(text,'read_only_prepare')+fn+'}\n')


def helper(name):
    return Path('oracle','review_'+name+'.rs').read_text()+'\n'


def instrument(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    s=p.read_text()
    i=s.index('fn violations(')
    j=s.index('\n}',i)
    body=s[i:j].replace('if let Err(reason) = check_command(root, units, unit) {',
            'let verdict=check_command(root, units, unit);\n    if let Err(reason) = verdict.clone() {')
    assert 'let verdict=' in body and body.endswith('    reasons')
    body=body[:-len('    reasons')]+'    lo_review_log(unit,&verdict,&reasons);\n    reasons'
    p.write_text(s[:i]+body+s[j:]+'\n'+reference(tree)+helper('sample')+helper('log'))


def adapter(dest):
    p=dest/'loop/src/units/table_checks.rs'
    fixture.intercept(p,'violations','        lo_review(unit,check_command(root,units,unit))')
    p.write_text(p.read_text()+'\n'+helper('adapter'))


def generator(tree,dest):
    p=dest/'loop/src/units/table_checks.rs'
    p.write_text(p.read_text()+'\n'+reference(tree)+helper('sample')+helper('adapter')+helper('compare'))


def vectors(paths):
    rows=sorted({line for p in paths for line in p.read_text().split('\n') if line})
    width=1
    calls=[]
    for row in rows:
        label,prep,ms,reason,errors=json.loads(row)
        output=b''.join(struct.pack('<I',len(s.encode()))+s.encode() for s in errors)
        width=max(width,len(output))
        cmd=encode((reason or '').encode())
        assignment=encode((prep or '').encode())
        calls.append(f'lo_review_case(command: {cmd}, id: {encode(label.encode())}, preparing: {str(prep is not None).lower()}, prepare: {assignment}, measured: {str(ms is not None).lower()}, ms: {ms or 0}, expected: {encode(output)})')
    header=f"""fn lo_review_case(command, id: Slice[u8], preparing: bool, prepare: Slice[u8], measured: bool, ms: u64, expected: Slice[u8]) -> u32:
	facets no_gc, fuel
	var bytes: FixedArray[u8, {width}]=fixed_new()
	let n=lo_units_violations(command:, id:, preparing:, prepare:, measured:, ms:, edit dst: bytes.as_mut_slice().take_mut(0))
	if n!=as_u64(expected.len): return 1
	let m=lo_units_violations(command:, id:, preparing:, prepare:, measured:, ms:, edit dst: bytes.as_mut_slice().take_mut(expected.len))
	if n!=m or not bytes.as_slice().eq_at(0,expected): return 2
	return 0
"""
    tests=[]
    assert rows
    for i in range(0,len(calls),16):
        tests.extend([f'pub fn test_lo_review_{i}() -> u32:','\tfacets no_gc, fuel'])
        for j,call in enumerate(calls[i:i+16],1):
            tests.append(f'\tif {call}!=0: return {j}')
        tests.append('\treturn 0')
    return len(rows),header+'\n'.join(tests)+'\n'


def faults(run,laser,path):
    source=Path('margin.lsrk').read_text().splitlines()[0]+'\n'
    source+=''.join(Path(n+'.lsrk').read_text() for n in ('catalog','table_checks','resource_lines','review'))
    changes={
        'count': ('size>>(8*i)','size>>(7*i)'),
        'probe': ('preparing and not lo_units_prepare', 'preparing and lo_units_prepare'),
        'advice': ('move binary','move binaries'),
        'limit': ('ms>3500:', 'ms>=3500:'),
        'absence': ('if not measured:', 'if measured:'),
        'command': ('if command.len!=0: size', 'if command.len==0: size'),
        'measured': ('ms, over 3500 ms','ms, over 3501 ms'),
        'declare': (' --check and declare',' --checks and declare'),
    }
    rejected=[]
    for label,(before,after) in changes.items():
        assert source.count(before)==1, label
        (path/'fault.lsrk').write_text(source.replace(before,after))
        run([laser,'build','fault.lsrk','--dev','--lean','--target=wasm32','-o','fault.wasm'],cwd=path)
        out=run(['node','oracle/review.js',path/'fault.wasm','oracle/review.jsonl'],reject=True)
        assert 'AssertionError' in out,(label,out[-250:])
        rejected.append(label)
    return dict(command='laser build fault.lsrk --dev --lean --target=wasm32 -o fault.wasm && node oracle/review.js fault.wasm oracle/review.jsonl',
                refused=rejected)
