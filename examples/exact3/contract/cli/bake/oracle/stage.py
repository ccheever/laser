"""Stage the lead's unmodified modules as siblings of the group entry."""
from pathlib import Path
import os
import shutil
import sys
import tempfile
import runpy

def stage(root, dst):
    shutil.copyfile(root / "vendor/style_api.lsrk", dst / "style_tree.lsrk")
    cli = Path(os.environ.get("BAKE_CLI", root.parent))
    shutil.copyfile(cli / "shared.lsrk", dst / "shared.lsrk")
    for name in "layout_frames tree_builder view_sites bake_eval bake_frames bake_scope baked_session bake_memo bake_catalog builder_ops".split():
        path = cli / "shared" / (name + ".lsrk")
        shutil.copyfile(path, dst / path.name)

    # Run the lead's staging function against the actual local sources,
    # including the mutated copy when running a campaign.
    helper = runpy.run_path(str(cli / "shared/oracle/stage_bake.py"))
    with tempfile.TemporaryDirectory(dir=dst) as directory:
        parent = Path(directory)
        (parent / "bake").symlink_to(root.resolve(), target_is_directory=True)
        helper["stage_bake"](parent, dst)

if __name__ == "__main__":
    stage(Path.cwd(), Path(sys.argv[1]))
