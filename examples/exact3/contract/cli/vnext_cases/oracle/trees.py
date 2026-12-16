"""Replay text and structural queries on public CST children in preorder."""
from pathlib import Path
import struct

from project import lit


def trees(work, rows):
    src = ['from "text.lsrk" import base_validate, base_scalar, base_compare',
           'from "radix.lsrk" import base_nibble',
           'from "number.lsrk" import base_digits']
    for file in ['shared', 'lex/grammar_table', 'lex/text', 'lex/lex_raw', 'lex/lib',
                 'cursor/cst_build', 'cursor/cst']:
        local = Path('vendor/contract/syntax') / (file+'.lsrk')
        assert local.read_bytes() == (Path('../../syntax') / (file+'.lsrk')).read_bytes()
        src.append(local.read_text())
    for i, row in enumerate(rows):
        if row['op'] != 'parse_cst':
            continue
        a = row['answer']
        events = a['events']
        packed = struct.pack('<%dI' % len(events), *events)
        expected = a['text'].encode()
        src.extend([
            f'pub fn test_cli_vnext_cases_tree_{i}() -> bool:',
            f'  let data={lit(packed)}',
            f'  var events: FixedArray[u32, {len(events)}]=fixed_new()',
            f'  for j in 0..<{len(events)}: events[j]=data.read_u32_le(j*4)',
            '  var state: FixedArray[u32, 4]=fixed_new()',
            f'  var stack: FixedArray[u32, {a["nodes"]}]=fixed_new()',
            f'  var dst: FixedArray[u8, {max(1,len(expected))}]=fixed_new()',
            f'  let r=cs_cst_query(events: events.as_slice(), text: {lit(row["src"].encode())}, offset: {a["offset"]}, edit stack: stack.as_mut_slice(), edit state: state.as_mut_slice(), edit dst: dst.as_mut_slice())',
            f'  if r.status!=CS_OK or r.value!={len(expected)}: return false',
            f'  if state[0]!={a["nodes"]} or state[1]!={a["leaves"]}: return false',
            f'  if state[2]!={a["hit"]} or state[3]!={int(a["balanced"])}: return false',
            f'  return dst.as_slice().eq_at(0,{lit(expected)})'])
    (work/'trees.lsrk').write_text('\n'.join(src)+'\n')
