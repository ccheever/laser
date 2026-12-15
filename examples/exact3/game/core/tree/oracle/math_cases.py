"""Only the interpolation tests need the game/math gm_between variants."""
from pathlib import Path
import re


def between(tree):
    defs={}
    for file in ("types","vector","scalar","mix","shader_fns","shaders/definitions"):
        for block in re.split(r"\n(?=\S)",(tree/"vendor/game/math"/(file+".lsrk")).read_text()):
            m=re.match(r"(?:pub )?(?:fn|record|const) (\w+)",block)
            if m:
                defs[m[1]]=block
    used=set()
    work=["gm_between","gm_between_as_given","gm_between_unsigned"]
    while work:
        n=work.pop()
        if n not in used:
            used.add(n)
            work.extend(re.findall(r"\b(?:GM|gm_)\w+",defs[n]))
    return "\n".join(block for name,block in defs.items() if name in used)+"\n"
