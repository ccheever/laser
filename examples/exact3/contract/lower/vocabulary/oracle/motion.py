"""Select whole verbatim declarations from the pinned motion provider."""
import re
from pathlib import Path

def provider(root,base):
    folder=root/'vendor/motion'
    definitions={}
    deps=[folder/name for name in (folder/'join').read_text().splitlines()]
    deps.extend(root/'vendor/kernel/style'/name for name in [
        'vendor/svg-parse/types.lsrk','vendor/svg-parse/text.lsrk','svg/length.lsrk',
        'style_viewport.lsrk','effects/paint.lsrk'])
    for path in deps:
        text=path.read_text()
        starts=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)',text,re.M))
        for i,m in enumerate(starts):
            assert m[1] not in definitions
            definitions[m[1]]=text[m.start():starts[i+1].start() if i+1<len(starts) else len(text)]
    supplied=set(re.findall(r'^(?:pub )?(?:fn|const|record|sum) (\w+)',base,re.M))
    used=set()
    adapter=(root/'motion.lsrk').read_text()
    pending=[adapter]
    while pending:
        for name in re.findall(r'\b\w+\b',pending.pop()):
            if name not in definitions or name in used or name in supplied: continue
            used.add(name)
            pending.append(definitions[name])
    return '\n'.join([body.expandtabs(2) for name,body in definitions.items() if name in used]+[adapter])
