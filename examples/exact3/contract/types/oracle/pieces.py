"""Join Plan's private, allocation-free message scanner from unchanged snapshots."""
from pathlib import Path
from functools import lru_cache
import re

FILES={
    "types":["PlanText"],
    "texts/common":["plan_texts_span","plan_texts_empty","plan_texts_space",
                    "plan_texts_skip","plan_texts_trim"],
    "texts/hour":["plan_texts_lower"],
    "texts/strings":["PlanTextsPiece","plan_texts_bad","plan_texts_expression","plan_texts_piece"],
}
def inputs():
    return [Path("vendor/plan",f+".lsrk") for f in FILES]

@lru_cache
def scanner():
    units=[]
    for p, names in zip(inputs(),FILES.values()):
        for name in names:
            match=re.search(r"(?m)^(?:fn|record) "+name+r"\b.*\n(?:\t.*\n)+",p.read_text())
            assert match,(p,name)
            units.append(match[0])
    return "\n".join(units)

def source(path):
    s=path.read_text()
    if path==Path("lead/strings.lsrk"):
        marker="// Join PlanText and plan_texts_piece here."
        assert s.count(marker)==1
        return s.replace(marker,scanner())
    return s
