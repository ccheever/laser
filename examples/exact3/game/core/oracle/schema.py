"""Supply the reader revision used by Schema's private Game Data fixtures."""
from pathlib import Path
import shutil
import sys

source = Path(__file__).resolve().parents[1]
root = Path(sys.argv[1]) / 'schema-tree'
core = root / 'game/core'
(core / 'base').mkdir(parents=True)
# Keep the group's check, tests and expected answers intact. Its check
# writes evidence into its source tree, so give it a private copy.
shutil.copytree(source / 'schema', core / 'schema',
                ignore=shutil.ignore_patterns('evidence.json', '__pycache__'))
for name in ('base', 'game/data', 'game/core/content', 'game/core/delivery',
             'game/core/vendor', 'game/core/types.lsrk'):
    (root / name).symlink_to(source.parents[1] / name)
for path in (source / 'base').iterdir():
    if path.name != 'data.join':
        (core / 'base' / path.name).symlink_to(path)
(core / 'base/data.join').symlink_to(source / 'base/schema.join')
