dependencies=["storage/directory"]
from pathlib import Path
import shutil

def prepare(rust, group, generated, run):
    # Replay the private keeps/compared contract in the original module.
    shutil.copyfile(rust/"engine/core/src/splices.rs","splices.rs")

native_cases=["splices","moves","splice_budget","limits","tree","blocks_budget"]
required=["core_splice_accepts","core_order_admit","core_order_visible","core_splice_width","core_splice_range"]
focus_keys={"splices":native_cases[1:3],"rope":native_cases[1:3],"base":["base"]}
focus_keys["tree"]=["limits","blocks_budget","tree"]
focus_keys["storage"]=focus_keys["tree"]
focus_keys["rank"]=focus_keys["tree"]
focus_keys["balance"]=["tree"]
native_cases.append("rotations")
focus_keys["rope"].append("rotations")
native_cases.append("contributions")
focus_keys["tree"].append("contributions")
native_cases.extend(["placed","prepared"])
native_cases.append("rewind")
focus_keys["storage"]=[*focus_keys["tree"],"rewind"]
