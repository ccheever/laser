"""Refresh the provider's private core from the same K used by the adapter."""
from pathlib import Path
import sys

def section(name, start='', stop=''):
    text = Path(name+'.lsrk').read_text()
    if start:
        text = text[text.index(start):]
    if stop:
        text = text[:text.index(stop)]
    return text.rstrip()+'\n\n'

def replace(text, start, end, code):
    i = text.index(start)
    return text[:i]+code+text[text.index(end,i):]

# The importable module uses the public sibling decimal API. Provider
# arguments use serde_json formatting, unlike Json::text's fixed display.
parse = replace(section('parse',stop='@export_abi'), '\tif c.native:', '\nfn jv_hex', '''\tvar bits: FixedArray[u64, 1]=fixed_new()
    if base_float(s: text, single: false, edit dst: bits.as_mut_slice())!=0: return 12
    if (bits[0]&0x7ff0000000000000)==0x7ff0000000000000: return 12
    v.tag=JV_FLOAT
    v.bits=bits[0]
    return 0
'''.replace('    ','\t'))
writer = section('json',stop='// A one-byte discriminator')
writer = writer.replace('return jv_num_text(edit buf:, tag: a.tag, bits: a.bits)', '''var text: FixedArray[u8, 350]=fixed_new()
    let n=base_display(bits: a.bits, single: false, json: true, edit dst: text.as_mut_slice())
    if n<0: return false
    return jv_part(edit buf:, s: text.as_slice(), at: 0, n: as_u32(n))'''.replace('    ','\t'))

# The validated plan can have forward references and an arbitrary root.
encoder = section('encode',stop='fn jv_encode(')
encoder = encoder.replace('fn jv_encode_tree(', 'fn jv_encode_tree(types: Arena[JvType], fields: Arena[JvField], root: u32, ')
encoder = replace(encoder,'\tvar types:', '\tvar stack:', '')
encoder = replace(encoder,'\tif not jv_types(', '\tif not stack.push(', '')
encoder = encoder.replace('ty: types.len-1', 'ty: root')
core = ('''// Private core generated from js/value K by oracle/publish.py.
from "number.lsrk" import base_float, base_display, base_digits
from "text.lsrk" import base_validate

''' + section('types', 'record JvNode:', 'record JvColumn:') +
    section('codec') + section('store',stop='fn jv_get(') +
    section('store','fn jv_add(','fn jv_flush(') + parse + writer +
    section('plan',stop='fn jv_plan(') +
    section('plan','fn jv_match(', '// Compare two roots') +
    section('session','const JV_HANDLE:', '\n') +
    section('decode',stop='fn jv_remove(') +
    section('decode','fn jv_answer(','fn jv_envelope(') + encoder)
path = Path('shared/value.lsrk')
marker = '// Public provider interface'
text = path.read_text()
output = core+text[text.index(marker):]
if sys.argv[1:]==['--write']:
    path.write_text(output)
elif text!=output:
    sys.exit('Shared core differs from source. Run python3 oracle/publish.py --write')
