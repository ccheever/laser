"""Stage importable modules and verbatim operations from the loader library."""
from pathlib import Path
import re
import shutil
import sys

sources = {
    "vendor/base/text": "base_compare base_scalar base_validate",
    "common": "loader_eq",
    "faults": """loader_add loader_sub loader_same_row loader_faults loader_pass
        loader_fault_start loader_fault_settle loader_enqueue loader_queue
        loader_transfer loader_fault_clock loader_fault_slot loader_fault_action""",
    "loaded": """loader_clock loader_next loader_refuse loader_partition
        loader_engine_from loader_prune loader_turn_index loader_turns loader_drive""",
    "cache": "loader_unlink loader_link loader_lookup",
    "core": """loader_init loader_slot loader_group loader_start loader_push loader_ask
        loader_unindex loader_complete loader_remember loader_cancel loader_retire""",
}

def core():
    parts = [Path("vendor/engine/api/model.lsrk").read_text(),
             Path("cache.lsrk").read_text().splitlines()[0]]
    for file, functions in sources.items():
        text = Path(file+".lsrk").read_text()
        for name in functions.split():
            function, = re.findall(r"^(?:@export_abi\n)?(?:pub )?fn "+name+r"\(.*\n(?:\t.*\n)+", text, re.M)
            parts.append(function)
    return "\n".join(parts)

def stage(dest):
    dest.mkdir(parents=True)
    for folder in ("shared", "vendor/engine/core-engine"):
        for path in Path(folder).glob("*.lsrk"):
            shutil.copyfile(path, dest/path.name)
    (dest/"loader_core.lsrk").write_text(core())

if __name__ == "__main__":
    stage(Path(sys.argv[1]))
