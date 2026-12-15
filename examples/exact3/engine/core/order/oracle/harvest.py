from pathlib import Path
import shutil

def prepare(rust, group, generated, run):
    # Replay the private keeps/compared contract in the original module.
    shutil.copyfile(rust/"engine/core/src/splices.rs","splices.rs")

native_cases=["splices","moves","splice_budget","limits","tree"]
required=["core_splice_accepts"]
focus_keys={"splices":native_cases[1:3],"rope":native_cases[1:3],"base":["base"]}
