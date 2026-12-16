"""Test each mutated implementation against its isolated providers and cases."""
import os
from pathlib import Path
import sys

from mutate import sweep
from sweep_inputs import inputs,suites


def main(names):
    target=Path(os.environ["CARGO_TARGET_DIR"])
    experiments=suites()
    assert set(names)<=set(experiments),names
    for name in names or experiments:
        dest=target/("sweep_"+name)
        dest.mkdir(exist_ok=True)
        for key,content in inputs(name,experiments[name]).items():
            (dest/key).write_bytes(content)
        sweep(name,dest,wasm=name!="undo")


if __name__=="__main__":
    main(sys.argv[1:])
