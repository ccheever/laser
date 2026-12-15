from shard import s
from pathlib import Path
src=(s/'device.lsrk').read_text()
for i,name in enumerate(['frame-schema.mjs','reply-schema.mjs','tests/frame-cases.hex'],1):
    b=(s/'ring'/name).read_bytes()
    literal=''.join('\\x%02x'%x for x in b)
    src+=f'''pub fn test_gd_generated_{i}() -> bool:
\tfacets no_gc, fuel
\tvar w: FixedArray[u32, 4096]=fixed_new()
\tvar buf: FixedArray[u8, 4096]=fixed_new()
\tvar dst: FixedArray[u8, {len(b)}]=fixed_new()
\tlet n=gd_file_bytes(edit w: w.as_mut_slice(), edit buf: buf.as_mut_slice(), edit dst: dst.as_mut_slice(), request: {i})
\treturn gd_equal(a: dst.as_slice(), b: b"{literal}", n: n)
'''
(s/'browser.lsrk').write_text(src)
