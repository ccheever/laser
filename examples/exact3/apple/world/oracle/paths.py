"""Keep both Cargo's executable path and the target on canonical paths."""
from pathlib import Path
import re

def executable(log, pattern, stem, target):
    match=re.search(pattern,log)
    assert match,pattern
    path=Path(match[1]).resolve(strict=True)
    assert path.is_file() and path.name.startswith(stem+'-') and path.is_relative_to(target.resolve()),path
    return path
