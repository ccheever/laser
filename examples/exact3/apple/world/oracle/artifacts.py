"""Generated evidence is always external to the working tree."""
import os
from pathlib import Path

def report(name):
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    directory=Path(os.environ.get('AW_REPORTS',target/'aw/reports')).resolve()
    directory.mkdir(exist_ok=True,parents=True)
    return directory/name
