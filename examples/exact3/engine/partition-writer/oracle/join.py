"""Link only the imported declarations. The pinned copies stay byte-identical."""
import re
from pathlib import Path

def source():
    modules=[]
    for line in Path('order').read_text().splitlines():
        file,*names=line.split()
        contents=Path(file).read_text()
        if names:
            parts=re.split(r'(?m)(?=^(?:pub )?(?:fn |record |const ))',contents)
            for name in names:
                part,=[p for p in parts if re.match(r'(?:pub )?(?:fn |record |const )'+name+r'\b',p)]
                # Attributes before a subsequent declaration belong to that declaration.
                modules.append(part.split('\n@')[0])
        else:modules.append(contents)
    return re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),'\n'.join(modules))
