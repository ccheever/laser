"""Expose the joined K requires expressions to replay without causing a trap."""
import re

# Calling outside the contract aborts a Pilot test. Read each actual
# precondition into a test-only bool function. The ABI drivers separately
# check that the exported calls enforce the same decisions with status 4.
def predicates(source):
    out = []
    for name, body in re.findall(r'^fn (color_\w+)\([^\n]+\n((?:\t[^\n]*\n)*)', source, re.M):
        conditions = re.findall(r'^\trequires (.*)$', body, re.M)
        if not conditions:
            continue
        args = "space: u32"
        if name == "color_mix":
            args = "a,b: ColorWide,how: ColorInterpolation"
        elif name == "color_hue":
            args = "method: u32"
        elif "w.space" in body:
            args = "w: ColorWide"
        expr = " and ".join(f"({c})" for c in conditions)
        out.append(f"fn {name}_guard({args}) -> bool:\n\treturn {expr}\n")
    return "\n" + "\n".join(out)
