"""Join the dependency's orphan step with its original records and helpers."""
from pathlib import Path
import re


def orphan_source():
    def declaration(file, prefix):
        text = (Path("vendor/layout/api/tree")/(file+".lsrk")).read_text()
        return re.search("^"+re.escape(prefix)+r"[^\n]*(?:\n\t[^\n]*)*", text, re.M)[0]

    parts = [("job_tree", "const LA_TREE_NONE:"), ("job_tree", "const LA_TREE_HEADER:"), ("job_tree", "const LA_TREE_ROW:"),
             ("job_tree", "fn la_tree_row("), ("order", "fn la_tree_child("),
             ("undo", "pub fn la_tree_orphan_end("), ("undo", "record LaRemovedNode:"), ("undo", "fn la_simple_tree_orphan_children(")]
    return "\n".join(declaration(*p) for p in parts)+"\n"
