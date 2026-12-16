import os
from pathlib import Path

def environment(work,kind,**values):
    return dict(os.environ,CARGO_TARGET_DIR=str(work/"targets"/kind),**values)
