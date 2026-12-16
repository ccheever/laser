"""Concatenate base dependencies as specified by base/ADOPT.md."""
import re

def joined(here, manifest):
    parts=[]
    for name in (here/manifest).read_text().split():
        text=(here/name).read_text()
        if name in ("layout_rows.lsrk","layout.lsrk"):
            text=re.sub(r'^from "[^"]+" import .*\n', "", text, flags=re.M)
            text=re.sub(r"^pub record ", "record ", text, flags=re.M)
        if name.startswith("vendor/base/"):
            text=re.sub(r'^from "[^"]+" import .*\n', '', text, flags=re.M)
            text=re.sub(r'^pub record ', 'record ', text, flags=re.M)
        parts.append(text)
    return "\n".join(parts)
