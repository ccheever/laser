"""Replay from the owner's actual field initializers and send body."""
from pathlib import Path
import re


def native_fields(code, owner, helper, expected):
    # laser test has no persistent host handle. Run the send body on
    # equivalent local fields and check both default state constructors.
    lines = Path(owner).read_text().splitlines()
    assert lines[0].startswith("owner ")
    send = next(i for i, line in enumerate(lines) if line.startswith("\tfn send("))
    fields = []
    checks = []
    for line in lines[1:send]:
        if not line:
            continue
        name, rest = line.strip().split(": ", 1)
        fields.append("\tvar " + line.strip())
        if name in expected:
            checks.append(f"\tlet initial_{name}={expected[name]}()")
            for field in re.findall(r"(\w+): ", rest.split("=", 1)[1]):
                checks.append(f"\tif {name}.{field}!=initial_{name}.{field}: return 1")
    assert code.count("// owner fields") == 1
    code = code.replace("\t// owner fields", "\n".join(fields + checks))
    body = lines[send + 2].strip().removeprefix("return ")
    assert body.startswith(helper + "(")
    # The encoded frame supplies a prefix of the fixed scratch arrays.
    arg, n = ("args", "n") if helper == "cp_session_send_registered" else ("ends", "count")
    assert body.endswith(f", op:, key:, {arg}:, edit msg:)")
    body = body.replace(f"{arg}:,", f"{arg}: {arg}.as_slice().take({n}),")
    body = body.replace("edit msg:)", "edit msg: msg.as_mut_slice())")
    assert code.count("OWNER_SEND()") == 1
    return code.replace("OWNER_SEND()", body)
