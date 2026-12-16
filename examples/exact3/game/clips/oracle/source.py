"""Join the ordered sources once, including imported row definitions."""
import re

def joined(here, manifest):
    parts=[]
    emitted=set()
    for name in (here/manifest).read_text().split():
        text=(here/name).read_text()
        if not name.startswith("vendor/"):
            for module in re.findall(r'^from "([^"]+)" import ',text,re.M):
                assert module in emitted, (name,module)
        if not name.startswith("vendor/") or name.startswith("vendor/base/"):
            text=re.sub(r'^from "[^"]+" import .*\n', '', text, flags=re.M)
            text=re.sub(r'^pub record ', 'record ', text, flags=re.M)
        parts.append(text)
        emitted.add(name)
    return "\n".join(parts)
