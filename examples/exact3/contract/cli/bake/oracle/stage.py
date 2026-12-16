"""Stage the lead's unmodified modules as siblings of the group entry."""
from pathlib import Path
import os
import shutil
import sys

def stage(root, dst):
    shutil.copyfile(root / "vendor/style_api.lsrk", dst / "style_api.lsrk")
    cli = Path(os.environ.get("BAKE_CLI", root.parent))
    shutil.copyfile(cli / "shared.lsrk", dst / "shared.lsrk")
    for name in "layout_frames tree_builder view_sites bake_eval bake_frames bake_scope baked_session".split():
        path = cli / "shared" / (name + ".lsrk")
        shutil.copyfile(path, dst / path.name)

if __name__ == "__main__":
    stage(Path.cwd(), Path(sys.argv[1]))
