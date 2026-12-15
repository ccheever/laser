"""Mirror the lead's source order and keep the vendored files unchanged."""
from pathlib import Path
import re
def join(body):
    if 'from "toml/reader.lsrk"' not in body:
        return '\n'.join(sorted(body.splitlines(),key=lambda line:not line.startswith("from ")))+'\n'
    base=Path("vendor/base")
    deps=['fields.lsrk','number.lsrk','text.lsrk','digest.lsrk','toml/reader.lsrk']
    code='\n'.join((base/f).read_text() for f in deps)+'\n'+body
    code=re.sub(r'^from .* import .*\n','',code,flags=re.M)
    return re.sub(r'^(?:  )+',lambda m:'\t'*(len(m[0])//2),code,flags=re.M)
