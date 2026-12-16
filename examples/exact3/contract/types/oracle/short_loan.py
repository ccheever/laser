"""Check which operation rejects an undersized loan before reading a row."""
import json
from pathlib import Path
import shutil


PROBES = {
    "checker": ("checker", {"checker_start":"ct_checker_begin",
                           "checker_reply":"ct_checker_next"}, ("checker",)),
    "advice": ("advice", {"target":"ct_handler_target", "parameter":"ct_handler_parameter",
                         "record":"ct_advice_record","display":"ct_advice_display"},
                ("inferred","lexical","checked","component_lookup","advice")),
    "component_lookup": ("components", {"component_begin":"ct_component_begin",
                              "component_infer":"ct_infer_occurrence"},
                         ("inferred","lexical","checked","component_lookup")),
    "refusals": ("refusals", {"refusal_read":"ct_refusal_find",
                              "refusal_write":"ct_refusal_edit"}, ("refusals",)),
    "checked_shapes": ("shapes", {"shapes":"ct_shape_edit"}, ("checked", "checked_shapes")),
    "type_rows": ("types", {"types":"ct_type_find"}, ("type_rows",)),
}


def check(ctx, module):
    kind, operations, providers = PROBES[module]
    work = ctx.work / ("short_" + kind)
    work.mkdir()
    for name in providers:
        shutil.copy(Path("shared", name + ".lsrk"), work)
    case = Path("oracle", "short_" + kind + ".lsrk")
    shutil.copy(case, work)
    output = json.loads(ctx.run(ctx.laser, "test", case.name, "--json", cwd=work, reject=True))
    assert output["failed"] == len(operations) and output["passed"] == 0
    failures = {f["test"]:f for f in output["failures"]}
    for label, operation in operations.items():
        test = "test_ct_short_" + label
        failure = failures[test]
        assert "ContractViolation" in failure["pilot"]
        assert "precondition failed on `" + operation + "`" in failure["pilot"]
        for arm in ("native-o3", "native-asan-ubsan"):
            assert failure[arm] == test + " 4 0", failure
        print("Rejected short loan", operation)
    return dict(operations=operations, sha256=ctx.sha(case), arms=output["arms"])


if __name__ == "__main__":
    import run
    for name in PROBES:
        check(run, name)
