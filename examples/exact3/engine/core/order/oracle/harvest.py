from pathlib import Path
import shutil

def prepare(rust, group, generated, run):
    # Replay the private keeps/compared contract in the original module.
    shutil.copyfile(rust/"engine/core/src/splices.rs","splices.rs")

native_cases=["splices","splice_budget"]
required=["core_splice_accepts"]
focus_keys={"splices":native_cases,"rope":native_cases,"base":["base"]}
