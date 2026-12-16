# Supplemental mutation runs

The TSVs are samples. They include compiler rejections and the runner
can refuse a stalled process. The semantic checks in evidence.json
count only the separate edits required by check.sh.

| Compiler revision | Modules | Source |
|---|---|---|
| 91ed8193ec878057442a32463ff2c33e4a7b57be | abi, codec, diagnostics, gesture, programs, recognizers, relations | Retained results at a29b299aa0 for unchanged modules |
| 3214567e49a7c269f30b969994aa3e2fde1541a2 | contacts, engine, holds, lib, session, spring, transitions | Changed implementation files and the two guard modules exercised by new audit cases |

All runs use seed 1. See README.md in the crate root for the three
commands and sampling limits. The new runs use 670 session calls and
827 browser calls. The engine and spring reruns add the direct spring
return checks. The final lib run also checks exact request sizes.
