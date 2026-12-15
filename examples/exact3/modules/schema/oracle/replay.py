"""Encode Rust vector rows for the same K comparison in all runs."""
from pathlib import Path
import re

def literal(data):
    return 'b"'+''.join(f'\\x{x:02x}' for x in data)+'"'


def replay(i,v):
    name,src,ok,value = v
    b = bytes.fromhex(value) if name=='materialize' or (name=='add_sources' and ok and src[9]==7) else value.encode()
    # A null outcome records a Rust panic. K refuses it without publishing.
    n = -2 if ok is None else (len(b) if ok else -3-len(b))
    size=max(1,len(b))
    prep,extra='',''
    if name in ('solve_closure','target_schema_digest','host_support_table_generate','release_check'):
        size+=len(src)*3
    if name.startswith(('generate_kotlin','generate_swift6','generate_rust')): size+=len(src)*2
    if name in ('protocol_routes','apple_access','android_permissions','materialize'):
        prep=f'  var work: FixedArray[u8, {max(16, len(src)*5)}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), '
        size=max(size, len(src)*2)
    if name=='interface':
        size=max(size+1024,len(src)*3,1024)
        prep=f'  var work: FixedArray[u8, {size}]=fixed_new()\n  var cache: FixedArray[u8, {size}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), edit cache: cache.as_mut_slice(), '
    if name in ('parse_read','source_files','mac_framework_alias','add_sources','implementation','release_for','inspect','release'):
        size=max(size+512,len(src)*6)
        prep=f'  var work: FixedArray[u8, {size}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), '
    if name.endswith('_from_toml'):
        words=16*(8+sum(src.count(c) for c in b'=,[.['))
        size+=512
        prep=f'  var work: FixedArray[u8, {max(1,len(src))}]=fixed_new()\n  var tape: FixedArray[u32, {words}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), edit tape: tape.as_mut_slice(), '
    if name in ('export_declaration_json','declaration','swift_pins'):
        size=max(size,len(src)*(5 if name=="swift_pins" else 2),256)
        prep=f'  var work: FixedArray[u8, {size}]=fixed_new()\n  var tape: FixedArray[u32, {size}]=fixed_new()\n'
        extra='edit work: work.as_mut_slice(), edit tape: tape.as_mut_slice(), '
    return f'''@export_abi
pub fn test_ms_{name}_{i}() -> bool:
  facets no_gc, fuel
  var buf: FixedArray[u8, {size}]=fixed_new()
{prep}  let result=ms_{name}(s: {literal(src)}, {extra}edit dst: buf.as_mut_slice())
  if result!={n}: return false
  return buf.as_slice().eq_at(0, {literal(b)})
'''


def join(paths):
    return "\n".join(re.sub(r"(?m)^from .* import .*", "", Path(p).read_text()).expandtabs(2) for p in paths)
