"""kmutate entry. The copied source directory contains only shared K files."""
from pathlib import Path
import os
import check
import seams

seams.probe(check.run,check.laser,check.work,Path(os.environ['KMUTATE_ROOT']),wasm=False)
