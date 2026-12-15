"""Select the dependency definitions for a single join in scratch."""
import re
from pathlib import Path

def defs(path,names):
    text=Path(path).read_text()
    parts=[]
    for name in names.split():
        parts.append(re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',text)[0])
    return '\n\n'.join(parts)

def dependencies():
    return '\n'.join([
        'from "text.lsrk" import base_validate, base_compare, base_scalar, base_find',
        'from "json.lsrk" import base_unquote',
        'from "number.lsrk" import base_digits',
        'from "types.lsrk" import WebSpan',
        defs('vendor/base/json.lsrk','BASE_JSON_HEX base_escape'),
        defs('vendor/style/writer.lsrk','num_byte num_char'),
        defs('vendor/style/position_try.lsrk','ks_append'),
        Path('vendor/style/debug_data.lsrk').read_text(),
        Path('vendor/style/debug.lsrk').read_text(),
        defs('vendor/grants/text.lsrk','gr_lower gr_digit gr_hex gr_eq gr_find gr_utf8'),
        defs('vendor/plan/types.lsrk','KH_NO kh_count kh_at kh_get kh_str kh_is'),
        defs('vendor/plan/bridge.lsrk','kh_axis kh_radix kh_tuples kh_digit kh_pin kh_window_with'),
        ])

def closure():
    src=dependencies()
    return src[:src.index("const BASE_JSON_HEX")]+src[src.index("fn num_byte"):]

def join():
    return '\n'.join([dependencies(),*(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))])
