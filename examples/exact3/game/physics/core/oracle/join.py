"""Select the transitive game math functions. Keep vendor bodies intact."""
from pathlib import Path
import re
def join():
    files=Path('modules').read_text().split()
    math=[]
    local=[]
    for p in files:
        code=Path(p).read_text()
        if p.startswith("vendor/game/math/") and not p.endswith("types.lsrk"):
            math.extend(re.split(r"(?m)(?=^(?:pub )?fn gm_)",code))
        else:local.append(code)
    used=set(re.findall(r"gm_\w+",'\n'.join(local)))
    for _ in range(len(math)):
        old=len(used)
        for chunk in math:
            m=re.match(r'(?:pub )?fn (gm_\w+)',chunk)
            if m and m[1] in used:used.update(re.findall(r"gm_\w+",chunk))
        if old==len(used):break
    selected=[c for c in math if not (m:=re.match(r'(?:pub )?fn (gm_\w+)',c)) or m[1] in used]
    return '\n'.join(local[:1]+selected+local[1:])
if __name__=='__main__':print(join())
