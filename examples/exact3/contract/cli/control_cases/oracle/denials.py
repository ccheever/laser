"""Use contract-lower's slot rules with captured style parser completions."""
from pathlib import Path
import shutil

def stage(cli,work):
    vendor=cli/'vendor'
    lower=vendor/'contract/lower'
    for m in ['number','fields']:
        shutil.copyfile(vendor/'base'/(m+'.lsrk'),work/(m+'.lsrk'))
    shutil.copyfile(lower/'types.lsrk',work/'types.lsrk')
    deny=(lower/'anatomy/deny.lsrk').read_text()
    params=(lower/'consumer/params_ops.lsrk').read_text()
    # The unrelated rows_of export would require the whole tags unit.
    deny=deny[:deny.index('@export_abi')]+deny[deny.index('fn cl_anatomy_is'):]
    (work/'denied.lsrk').write_text('from "number.lsrk" import base_float\n'+params+'\n'+deny)

def write(work,logs,literal):
    lines=['''from "denied.lsrk" import cl_anatomy_slot_denied

fn cli_denial(row, value: Slice[u8], reply: u32, det: f64, expected: Slice[u8]) -> bool:
  facets no_gc, fuel
  var dst: FixedArray[u8,512]=fixed_new()
  let n=cl_anatomy_slot_denied(row:,value:,reply:,det:,edit dst: dst.as_mut_slice())
  return n==expected.len and dst.as_slice().eq_at(0,expected)
''']
    for line in logs:
        if not line.startswith('deny\t'):continue
        _,row,value,reply,det,msg=line.split('\t')
        r,v,out=[literal(bytes.fromhex(t)) for t in (row,value,msg)]
        lines.append(f'pub fn test_cli_deny_{len(lines)}() -> bool:\n'
                     f'  return cli_denial(row: {r},value: {v},reply: {reply},det: {det},expected: {out})\n')
    assert len(lines)==30,len(lines)
    (work/'denied_test.lsrk').write_text('\n'.join(lines))

if __name__=='__main__':
    import os
    from vectors import literal
    work=Path.cwd()
    stage(Path(os.environ['C']),work)
    write(work,[l for p in (work/'it/anatomy_slot').glob('*.log') for l in p.read_text().splitlines()],literal)
