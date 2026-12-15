from pathlib import Path
import re

def implementation(types,group="all"):
    body=types.read_text()
    if group in ("all","columns"):
        text=Path("vendor/base/004/text.lsrk").read_text()
        body+=text[text.index("pub fn base_scalar("):text.index("// Case data")]
        body+=text[text.index("pub fn base_whitespace("):]
        body+=Path("vendor/base/005/libm/integral.lsrk").read_text()
    for file in Path("join.txt").read_text().splitlines():
        if group!="all" and Path(file).stem!=group:
            if not (group=="columns" and file.startswith("vendor/") or group in ("regions","columns") and file=="links.lsrk"):
                continue
        body+="\n"+re.sub('^from .*\n','',Path(file).read_text(),flags=re.M)
    return body+"\n"
