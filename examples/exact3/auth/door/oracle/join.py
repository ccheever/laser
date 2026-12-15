"""Select whole declarations from unchanged snapshots. Keep their private names."""
import re
from pathlib import Path

def declarations(path, names):
    src = Path('vendor',path+'.lsrk').read_text()
    items = re.split(r'(?m)(?=^(?:pub )?(?:record|fn|const|sum) )',src)
    parts = []
    for name in names.split():
        matches = [x for x in items if re.match(r'^(?:pub )?(?:record|fn|const|sum) '+name+r'\b',x)]
        assert len(matches)==1, name
        parts.append(matches[0].split('\n@export_abi')[0].rstrip()+'\n')
    return '\n'.join(parts)

def join():
    return '\n'.join([
        declarations('base/text','base_scalar base_validate base_find base_compare'),
        declarations('base/ascii','base_ascii_byte base_ascii_eq'),
        declarations('base/radix','base_hex_digit base_padded'),
        declarations('store/api/store','sapi_copy sapi_word'),
        declarations('plan/types','PLAN_NONE PlanValue'),
        declarations('plan/values/fields','plan_values_equal_at plan_values_field_index'),
        declarations('plan/values/scalar','plan_value_bool'),
        Path('vendor/engine/origin-start/path.lsrk').read_text(),
        *(p.read_text() for p in sorted(Path('.').glob('*.lsrk')))
    ])
