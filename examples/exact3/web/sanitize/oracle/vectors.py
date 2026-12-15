"""Pack exact Rust result rows for the three interpreters and Wasm."""
from pathlib import Path
import struct

OPS = ['escape_inline_script','escape_inline_style','image_runtime_js','media_runtime_js',
       'href_runtime_js','route_href_runtime_js','fragment_href_runtime_js','wrap_fragment_href',
       'admit_dynamic_svg_tag','namespace_svg_def_id','svg_local_ref','admit_dynamic_svg_attr',
       'admit_dynamic_css_value','admit_mathml_tag_and_attr','admit_url_scheme','allowed_schemes',
       'allowed_schemes_pattern','runtime_safe_href_js','raster_pattern','sanitize_table']


def packed(row):
    op, n, a,b,c, schemes, code, result = row.split('\t')
    custom = [bytes.fromhex(s) for s in schemes.split(':')[:-1]]
    ends = [sum(map(len,custom[:i+1])) for i in range(len(custom))]
    fields = [bytes.fromhex(h) for h in (a,b,c,result)] + [b''.join(custom)]
    header = struct.pack('<9I', OPS.index(op),int(n),int(code)+10,len(ends),*map(len,fields))
    return header+struct.pack('<%dI'%len(ends),*ends)+b''.join(fields)


def groups(rows):
    data = b''
    for row in rows:
        record = packed(row)
        if data and len(data)+len(record)>8192:
            yield data
            data=b''
        data+=record
    if data:
        yield data


def tests(rows):
    for i,chunk in enumerate(groups(rows)):
        literal = ''.join('\\x%02x'%c for c in chunk)
        yield f'pub fn test_web_sanitize_{i}() -> u32:\n\tfacets fuel\n\treturn web_sanitize_rows(b"{literal}")\n'
