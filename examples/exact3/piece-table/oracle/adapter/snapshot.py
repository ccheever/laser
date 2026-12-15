"""Copy the unmodified inputs, leaving repository state and build output behind."""
from pathlib import Path
import shutil
import sys

source, workspace = map(Path, sys.argv[1:])
shutil.copytree(source, workspace, symlinks=True, dirs_exist_ok=True,
                ignore=lambda path, names: {'.git', 'target'} if Path(path) == source else set())
