"""Apply lane sweep ceilings only to isolated copies of older group drivers."""
import hashlib
from pathlib import Path

LIMITS = {
    "selection": ("drawing_audit.py", '"--max", "1000"', '"--max", "40"'),
    "seeds": ("mutations.py", "['kmutate',source,", "['kmutate',source,'--max','40',"),
    "haptics": ("mutate.py", '["kmutate",name+".lsrk",', '["kmutate",name+".lsrk","--max","40",'),
}


def bound(clone, group):
    if group not in LIMITS:
        return None
    name, before, after = LIMITS[group]
    file = Path(clone)/group/"oracle"/name
    if not file.is_file():
        return None
    text = file.read_text()
    if before not in text or (group != "selection" and "--max" in text):
        return None
    if text.count(before) != 1:
        raise ValueError("ambiguous sweep option in " + str(file))
    body = text.replace(before, after)
    file.write_text(body)
    print("K mutation limit of 40 in the private copy of", group, name, flush=True)
    return dict(file=name, limit=40, original=hashlib.sha256(text.encode()).hexdigest(),
                staged=hashlib.sha256(body.encode()).hexdigest())
