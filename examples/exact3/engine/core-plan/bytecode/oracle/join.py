"""Link selected provider declarations once, in the lead's group order."""
import os
from pathlib import Path
import re

TYPES = Path(os.environ.get("CP_TYPES", "../types.lsrk"))
RECORDS = ("CpInstruction", "CpLiteral", "CpClipboardSite")


def project(path, names):
    blocks = re.split(r"(?=^(?:pub )?(?:fn|const|record) )", Path(path).read_text(), flags=re.M)
    selected = []
    for name in names.split():
        pattern = r"(?:pub )?(?:fn|const|record) " + name + r"\b"
        selected.append(next(block for block in blocks if re.match(pattern, block)))
    return "".join(selected).replace("@export_abi\n", "")


def providers():
    return (project("vendor/base/text.lsrk", "base_compare") +
            project("vendor/plan/types.lsrk", "PLAN_NONE PlanCode plan_code_fit") +
            project("vendor/plan/unsettled.lsrk",
                    "PLAN_CODE_BAD_ROW plan_unsettled_body plan_code_derive plan_code_alias plan_code_next_alias plan_read_code") +
            project("vendor/plan/sources.lsrk",
                    "PLAN_RUNNER_OWNED_SOURCES plan_semantics_words plan_is_account_source "
                    "plan_runner_owned_source plan_host_owned_source")).rstrip() + "\n"


def join():
    # The parent graph already provides ce_instruction and validation.
    # The manifest supplies the same plan and comparison code to both builds.
    paths = Path("join.txt").read_text().splitlines()
    if Path(paths[0]).read_text() != providers():
        raise ValueError("vendor projection differs from the bytecode snapshot")
    source = (TYPES.read_text() +
            project("vendor/core-eval/strings.lsrk", "CE_BAD CE_SPACE") +
            project("vendor/core-eval/wire.lsrk", "CE_WIDTH ce_instruction") +
            project("vendor/base/text.lsrk", "base_compare base_scalar base_validate") +
            providers().removeprefix(project("vendor/base/text.lsrk", "base_compare")) +
            "\n" + "".join(Path(name).read_text() + "\n" for name in paths[1:]))

    names = re.findall(r"^(?:pub )?(?:fn|const|record|sum|owner) +(\w+)", source, re.M)
    duplicates = sorted({name for name in names if names.count(name) > 1})
    if duplicates:
        raise ValueError(f"duplicate declarations in bytecode join: {duplicates}")
    return source


def native(work):
    schema = TYPES.read_text()
    (work / "types.lsrk").write_text(schema)
    imports = "".join(f'from "types.lsrk" import {name}\n' for name in RECORDS)
    return imports + join().removeprefix(schema)


if __name__ == "__main__":
    print(join())
