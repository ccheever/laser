from pathlib import Path
import shutil

dependencies = ["storage/directory"]
required = ["core_splice_accepts", "core_order_admit", "core_order_visible",
            "core_splice_width", "core_splice_range"]
native_cases = [
    "splices", "moves", "splice_budget", "rotations", "retire",
    "limits", "blocks_budget", "tree", "contributions", "placed",
    "prepared", "rewind", "split_budget",
]
tree = ["limits", "blocks_budget", "tree", "contributions", "split_budget"]
focus_keys = {
    "base": ["base"],
    "splices": ["moves", "splice_budget"],
    "rope": ["moves", "splice_budget", "rotations"],
    "retire": ["retire"],
    "tree": tree,
    "storage": [*tree, "rewind"],
    "rank": [*tree, "base"],
    "balance": ["tree", "split_budget"],
}

def prepare(rust, group, generated, run):
    # Exercise keeps and drop_async inside the original private module.
    shutil.copyfile(rust/"engine/core/src/splices.rs", "splices.rs")
    with Path("splices.rs").open("a") as f:
        f.write('\ninclude!("release.rs");\n')
native_cases+=["occupancy","rope_boundaries"]
focus_keys["rope"].append("rope_boundaries")
focus_keys["storage"].append("occupancy")
focus_keys["balance"].append("occupancy")
native_cases.append("origin_edit")
focus_keys["splices"].append("origin_edit")
