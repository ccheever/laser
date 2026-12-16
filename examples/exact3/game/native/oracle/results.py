"""One output directory for fresh evidence and the inputs of a staged run."""
import os
from pathlib import Path

output=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'game-native'
output.mkdir(parents=True,exist_ok=True)
evidence=output/'evidence.json'
cases=output/'cases.tsv'
