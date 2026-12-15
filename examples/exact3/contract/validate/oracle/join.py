"""Join sources.txt into one K module. Vendored files keep their import
lines on disk; in the joined module every name is already declared."""
from pathlib import Path
import re


def join(root=None):
    root = Path(root or Path.cwd())
    parts = []
    for name in (root/'sources.txt').read_text().split():
        source = (root/(name+'.lsrk')).read_text().expandtabs(2)
        parts.append(re.sub(r'(?m)^from .* import .*$', '', source))
    return '\n'.join(parts)
