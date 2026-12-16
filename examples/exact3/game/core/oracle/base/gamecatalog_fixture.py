"""Build the acceptance games with their original list namespace."""
import os
from pathlib import Path
import shutil

src = Path(os.environ["RUST_TREE"])/"game/core/tests/games"
shutil.copytree(src, "games", dirs_exist_ok=True)
