"""One ordered Base 006 implementation per compilation unit."""
import re

modules='fields text number radix pull ignore json digest'.split()
parts=['vendor/base/'+name for name in modules]

def read(path):
    body=re.sub(r'(?m)^from .* import .*\n','',path.read_text())
    if path.name=='digest.lsrk' and path.parent.name=='base':
        # The published digest uses two spaces per level. K joins use tabs.
        return re.sub(r'(?m)^(?:  )+',lambda m:'\t'*(len(m[0])//2),body)
    return body
