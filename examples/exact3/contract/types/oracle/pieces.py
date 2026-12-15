"""Join Plan's message scanner and vocabulary lookup from unchanged snapshots."""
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
SCHEMA=Path("vendor/plan/schema/runtime.lsrk")

def inputs():
    return [Path("vendor/plan",f+".lsrk") for f in FILES]+[SCHEMA]

def select(names_by_file):
    units=[]
    for p,names in names_by_file:
        for name in names:
            match=re.search(r"(?m)^(?:pub )?(?:fn|record) "+name+r"\b.*\n(?:\t.*\n)+",p.read_text())
            assert match,(p,name)
            units.append(match[0])
    return "\n".join(units)

@lru_cache
def scanner():
    return select(zip(inputs()[:-1],FILES.values()))

@lru_cache
def vocabulary():
    return select([(SCHEMA,["plan_schema_span","plan_schema_vocabulary"])])

def source(path):
    s=path.read_text()
    if path==Path("lead/strings.lsrk"):
        marker="// Join PlanText and plan_texts_piece here."
        assert s.count(marker)==1
        return s.replace(marker,scanner())
    if path==Path("lead/shadows.lsrk"):
        marker="// Join plan_schema_vocabulary here."
        assert s.count(marker)==1
        return s.replace(marker,vocabulary())
    return s
