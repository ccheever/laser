from pathlib import Path
import re

keep={
    'vendor/game/core/registry.lsrk': ['gc_registration_supplied_ids'],
    'vendor/base/006/text.lsrk': ['base_find','base_scalar','base_validate'],
    'vendor/base/006/number.lsrk': ['base_digits'],
    'vendor/game/math/vector.lsrk': ['gm_'+n for n in ['finite','v3_add','v3_scale','cross','q_rotate']],
    'vendor/game/core/chance.lsrk': ['gc_roll_key_words_str','gc_roll_key_words','gc_name_words'],
}
parts=[]
for file in Path('modules').read_text().split():
    text=Path(file).read_text()
    if file in keep:
        if file.endswith('/registry.lsrk'):
            parts.append(re.search(r'(?m)^const GC_SCHEMA_NONE:.*',text)[0])
        for name in keep[file]:
            parts.append(re.search(r'(?m)^(?:pub )?fn '+name+r'\(.*(?:\n\t.*)*',text)[0])
    else:
        parts.append(text)
joined='\n'.join(parts)
from audit import audit
audit(joined)
if __name__=="__main__": print(joined)
