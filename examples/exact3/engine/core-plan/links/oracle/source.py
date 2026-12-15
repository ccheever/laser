from pathlib import Path
from collections import Counter
import re

def implementation(types,group="all"):
    body=types.read_text()
    if group in ("all","columns"):
        text=Path("vendor/base/004/text.lsrk").read_text()
        body+=text[text.index("pub fn base_scalar("):text.index("// Case data")]
        body+=text[text.index("@export_abi\npub fn base_whitespace("):]
        body+=Path("vendor/base/005/libm/integral.lsrk").read_text()
        body+=Path("vendor/base/004/fields.lsrk").read_text()
        reader=Path("vendor/base/004/number.lsrk").read_text()
        body+=reader.split("@export_abi")[0].split("\n",1)[1]
        assert Path("vendor/float.lsrk").read_text() in reader
    for file in Path("join.txt").read_text().splitlines():
        if group!="all" and Path(file).stem!=group:
            if not (group=="columns" and file.startswith("vendor/") or group in ("regions","columns") and file=="links.lsrk"):
                continue
        body+="\n"+re.sub('^from .*\n','',Path(file).read_text(),flags=re.M)
    symbols=Counter(re.findall(r"^(?:pub )?(?:fn|const|sum|record|owner) (\w+)",body,re.M))
    duplicates=[n for n,c in symbols.items() if c>1]
    if duplicates:
        raise ValueError(f"duplicate joined names: {duplicates}")
    return body+"\n"
