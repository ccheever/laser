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

def modules():
    return sorted(p for p in Path('.').glob('*.lsrk') if p.name!='types.lsrk')

def body(path):
    return re.sub(r'^from "types.lsrk" import [^\n]+\n', '', path.read_text(), flags=re.M)

def prepare(folder):
    import shutil
    shutil.copyfile('types.lsrk',folder/'types.lsrk')

def direct_tests():
    tests = [Path('oracle/private.lsrk'),Path('oracle/packed.lsrk'),Path('oracle/source_packet.lsrk'),*sorted(Path('oracle/tests').glob('*.lsrk'))]
    return '\n'.join(p.read_text() for p in tests)

def join():
    # The vendor subset shares private helpers. Consolidate only the
    # type imports for this root. The compiler loads their real sibling.
    types=set()
    for p in modules():
        for row in p.read_text().splitlines():
            if row.startswith('from "types.lsrk" import '):
                types.update(row.split(' import ')[1].split(', '))
    imports='from "types.lsrk" import '+', '.join(sorted(types))

    return '\n'.join([
        imports,
        declarations('base/text','base_scalar base_validate base_find base_compare'),
        declarations('base/ascii','base_ascii_byte base_ascii_eq'),
        declarations('base/radix','base_hex_digit base_padded'),
        Path('vendor/store/api/store.lsrk').read_text(),
        Path('vendor/engine/api/model.lsrk').read_text(),
        declarations('plan/types','PLAN_NONE PlanValue'),
        declarations('plan/values/fields','plan_values_equal_at plan_values_field_index'),
        declarations('plan/values/scalar','plan_value_bool'),
        *(Path('vendor/engine/origin-start',name+'.lsrk').read_text()
          for name in ('path','refused','account','launch','run')),
        *(body(p) for p in modules())
    ])
