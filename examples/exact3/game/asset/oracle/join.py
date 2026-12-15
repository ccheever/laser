from pathlib import Path
import re

keep={
    'vendor/base/002/text.lsrk': ['base_find','base_scalar','base_validate'],
    'vendor/game/math/vector.lsrk': ['gm_'+n for n in ['finite','v3_add','v3_scale','cross','q_rotate']],
    'vendor/game/core/chance.lsrk': ['gc_roll_key_words_str','gc_roll_key_words','gc_name_words'],
}
parts=[]
for file in Path('modules').read_text().split():
    text=Path(file).read_text()
    if file in keep:
        for name in keep[file]:
            parts.append(re.search(r'(?m)^(?:pub )?fn '+name+r'\(.*(?:\n\t.*)*',text)[0])
    else:
        parts.append(text)
joined='\n'.join(parts)
calls=set(re.findall(r'\b((?:g[acmd]|base)_\w+)\(',joined))
declared=set(re.findall(r'\bfn (\w+)\(',joined))
assert not calls-declared,calls-declared
print(joined)
