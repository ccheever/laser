"""Exercise each query fault with every recorded row for these two K modules."""
import json
import os
from pathlib import Path
import re
import sys

import replay

sys.path.append(str(Path.cwd().parent / "oracle"))
import native_report


def run(folder):
    faults = {"timer":"timer_count!=0", "list":"kind==4", "reports":"events[i]==65",
              "submit":"event: 6", "input":"event: 37", "change":"event: 1",
              "edges":"id>=43", "field":"kind: 5", "node":"nodes[at]==5"}
    env = os.environ.copy()
    if env.get("AT_SDKROOT"):
        env["SDKROOT"] = env["AT_SDKROOT"]
    source = "\n".join(Path(name+".lsrk").read_text() for name in ("queries","fields"))
    tests = []
    for i, row in enumerate(replay.rows()):
        if "field_edges" not in row:
            continue
        lines = [f"pub fn test_at_selection_{i}() -> bool:", "\tfacets fuel"]
        for key in ("nodes", "events", "bindings"):
            lines.append(f"\tlet {key}={replay.byte_literal(row[key])}")
        def expect(call, answer):
            lines.append(f"\tif at_selection_{call}!={str(answer).lower()}: return false")
        expect(f"required_inputs(nodes:, timer_count: {row['timers']})", row["required"])
        expect("reports(nodes:, events:)", row["reports"])
        for event, answer in row["handles"]:
            expect(f"field_handles(nodes:, events:, event: {event})", answer)
        expect("field_submit(nodes:, events:)", row["submit"])
        expect("field_completion(nodes:, events:)", row["completion"])
        expect("field_insets(nodes:, bindings:)", row["field_edges"])
        expect("content_insets(nodes:, bindings:, kind: 1)", row["text_edges"])
        tests.append("\n".join(lines + ["\treturn true\n"]))
    path = folder/"field_seeds.lsrk"
    def run_case(name, program):
        path.write_text(program + "\n" + "\n".join(tests))
        return native_report.run(folder, env, path.name, len(tests),
                                 seed="test_at_selection_" if name else None,
                                 log="fields-" + (name or "control") + ".log")
    control = run_case(None, source)
    refused = {}
    for name, fragment in faults.items():
        if fragment not in source:
            raise ValueError(fragment)
        changed = re.sub(r"\d+$", lambda m:str(int(m[0])+1), fragment)
        refused[name] = run_case(name, source.replace(fragment, changed, 1))
        print(name, refused[name], flush=True)
    return dict(command=native_report.command(path.name), vectors=control, refused=refused)


if __name__ == "__main__":
    folder = Path(os.environ["AT_WORK"])/"selection"
    (folder/"query_seeds.json").write_text(json.dumps(run(folder), indent=2)+"\n")
