"""Check which operation rejects an undersized loan before reading a row."""
import json
from pathlib import Path
import shutil


PROBES = {
    "checked_shapes": ("shapes", "ct_shape_edit", ("checked", "checked_shapes")),
    "type_rows": ("types", "ct_type_find", ("type_rows",)),
}


def check(ctx, module):
    kind, operation, providers = PROBES[module]
    work = ctx.work / ("short_" + kind)
    work.mkdir()
    for name in providers:
        shutil.copy(Path("shared", name + ".lsrk"), work)
    case = Path("oracle", "short_" + kind + ".lsrk")
    shutil.copy(case, work)
    output = json.loads(ctx.run(ctx.laser, "test", case.name, "--json", cwd=work, reject=True))
    assert output["failed"] == 1 and output["passed"] == 0
    failure, = output["failures"]
    test = "test_ct_short_" + kind
    assert failure["test"] == test and "ContractViolation" in failure["pilot"]
    assert "precondition failed on `" + operation + "`" in failure["pilot"]
    for arm in ("native-o3", "native-asan-ubsan"):
        assert failure[arm] == test + " 4 0", failure
    print("Rejected short loan", operation)
    return dict(operation=operation, test=test, sha256=ctx.sha(case), arms=output["arms"])


if __name__ == "__main__":
    import run
    for name in PROBES:
        check(run, name)
