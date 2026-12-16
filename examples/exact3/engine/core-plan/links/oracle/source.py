from pathlib import Path
from collections import Counter
import re

def implementation(types,group="all"):
    body=types.read_text()
    text=Path("vendor/base/text.lsrk").read_text()
    body+=text[:text.index("@export_abi\npub fn base_find(")]
    if group in ("all","columns"):
        body+=text[text.index("pub fn base_scalar("):text.index("// Case data")]
        for line in text.splitlines():
            if line.startswith(("const BASE_FLAGS:", "const BASE_PAGES:")):
                body+=line+"\n"
        body+=text[text.index("fn base_flags("):text.index("@export_abi\npub fn base_alphabetic(")]
        body+=text[text.index("@export_abi\npub fn base_whitespace("):text.index("@export_abi\npub fn base_control(")]
        body+=Path("vendor/base/libm/integral.lsrk").read_text()
    if group in ("all","dispatch"):
        shared=(types.parent/"shared/region_dispatch.lsrk").read_text()
        body+="\n"+re.sub('^from .*\n','',shared,flags=re.M)
    for file in Path("join.txt").read_text().splitlines():
        if group!="all" and Path(file).stem!=group:
            if not (group=="columns" and file.startswith("vendor/") or group in ("regions","columns","dispatch") and file=="links.lsrk"):
                continue
        fragment=Path(file).read_text()
        if file=="vendor/base/fields.lsrk":
            body+=fragment
        elif file=="vendor/base/number.lsrk":
            # The shared manifest supplies the complete snapshot. Only the
            # reader and base_float are used by the standalone ABI.
            reader,read_float,_=fragment.split("@export_abi",2)
            body+=reader.split("\n",1)[1]+"\n@export_abi"+read_float.rstrip()+"\n"
        else:
            body+="\n"+re.sub('^from .*\n','',fragment,flags=re.M)
    symbols=Counter(re.findall(r"^(?:pub )?(?:fn|const|sum|record|owner) (\w+)",body,re.M))
    duplicates=[n for n,c in symbols.items() if c>1]
    if duplicates:
        raise ValueError(f"duplicate joined names: {duplicates}")
    return body+"\n"
