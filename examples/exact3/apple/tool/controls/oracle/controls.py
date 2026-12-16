"""Use the common hook harness from the tool root with private build products."""
import json
import os
from pathlib import Path
import platform
import sys

sys.path.insert(0, str(Path("oracle").resolve()))
import check
import compiler_guard
import replay

work = check.work


def main():
    identity = compiler_guard.identity()
    command = check.harvest()
    cases = [r for r in replay.inputs() if r.get("writer") == "editor"]
    source = replay.assemble(work)
    (work / "apple_tool.lsrk").write_text(source)
    build = check.compile_k("apple_tool.lsrk", "--static-lib", "libat.a", "--emit-abi", "abi")
    result = check.suite("editors.lsrk", source + "\n" + replay.replay(cases), len(cases))
    compiler_guard.verify(identity)
    report = dict(**identity, exact3_pin=os.environ["EXACT3_PIN"], host=platform.platform(),
                  rustc=check.run(["rustc", "--version"]).strip(), rung1=build,
                  rung2=dict(oracle=command, editor=result), rung3=dict(claimed=False))
    Path("controls/evidence.json").write_text(json.dumps(report, indent=2) + "\n")


if __name__ == "__main__":
    main()
