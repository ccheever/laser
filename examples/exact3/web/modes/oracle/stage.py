"""Select the dependency definitions for a single join in scratch."""
import re
from pathlib import Path

def defs(path,names):
    text=Path(path).read_text()
    parts=[]
    for name in names.split():
        parts.append(re.search(r'(?m)^(?:pub )?(?:fn|record|const) '+name+r'\b[^\n]*(?:\n\t[^\n]*)*',text)[0])
    return '\n\n'.join(parts)

def numeric():
    # Only reachable exact-num definitions enter the standalone build.
    by_name={}
    for path in sorted(Path("vendor/num").glob("*.lsrk")):
        for name in re.findall(r'(?m)^(?:pub )?(?:fn|record|const) (\w+)',path.read_text()):
            by_name[name]=path
    available={'num_byte','num_char'}
    missing=['num_float','num_unsigned']
    body=[]
    while missing:
        name=missing.pop()
        if name in available: continue
        available.add(name)
        part=defs(by_name[name],name)
        body.append(part)
        missing.extend(sorted(set(re.findall(r'\b(?:num_|Num)\w+',part))-available))
    return '\n'.join(reversed(body))

def dependencies():
    return '\n'.join([
        'from "text.lsrk" import base_validate, base_compare, base_scalar, base_find',
        'from "json.lsrk" import base_unquote',
        'from "number.lsrk" import base_digits',
        'from "types.lsrk" import WebSpan',
        defs('vendor/base/json.lsrk','BASE_JSON_HEX base_escape'),
        defs('vendor/style/writer.lsrk','num_byte num_char'),
        numeric(),
        defs('vendor/style/position_try.lsrk','ks_append'),
        defs('vendor/style/error_names.lsrk','KS_NAME_STYLEID KS_NAME_PROPID KS_FMT_STYLEVALUEERROR'),
        defs('vendor/style/error.lsrk','ks_error_symbol'),
        Path('vendor/style/debug_data.lsrk').read_text(),
        Path('vendor/style/debug.lsrk').read_text(),
        defs('vendor/grants/text.lsrk','gr_lower gr_digit gr_hex gr_eq gr_find gr_utf8'),
        defs('vendor/plan/types.lsrk','KH_NO kh_count kh_at kh_get kh_str kh_is'),
        defs('vendor/plan/bridge.lsrk','kh_axis kh_radix kh_tuples kh_digit kh_pin kh_window_with'),
        ])

def closure():
    src=dependencies()
    # The lead coalesces whole files by digest. Supply exact-num through
    # order so edits and modes share a single set of private definitions.
    return src[:src.index("const BASE_JSON_HEX")]+src[src.index("fn ks_append"):]

def join():
    return '\n'.join([dependencies(),*(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))])
