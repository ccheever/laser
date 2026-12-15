"""Identify the changed declaration without importing any source from outside the copy."""
import hashlib
from pathlib import Path
import re


def fingerprints(path):
    text=Path(path).read_text()
    decls=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum) (\w+)',text,re.M))
    result={}
    for i,m in enumerate(decls):
        end=decls[i+1].start() if i+1<len(decls) else len(text)
        result[m[1]]=hashlib.sha256(text[m.start():end].encode()).hexdigest()
    return result
