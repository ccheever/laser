"""kmutate entry. The copied source directory contains only shared K files."""
from pathlib import Path
import os
import check
import seams

test={'coverage':seams.probe,'walk':seams.walk_tests,
      'baseline':seams.baseline_tests,'baseline_owner':seams.owner_mutation}[os.environ.get('GRID_MUTANT','coverage')]
test(check.run,check.laser,check.work,Path(os.environ['KMUTATE_ROOT']),wasm=False)
