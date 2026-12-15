"""Inputs from the formatter integration cases and bounded Pilot batches."""
import re


def cases(tests):
    literals = sorted({s for s in re.findall(r'"(?:[^"\\]|\\.)*"', tests) if r'\n' in s})
    assert len(literals) == 17
    return "BTreeSet::from([" + ",".join(v+".to_string()" for v in literals) + "])\n"


def chunks(data, prefix, function, blob):
    results = [b""]
    for row in data.splitlines():
        parsed = bytes.fromhex(row)
        if len(results[-1])+len(parsed) > 16000:
            results.append(b"")
        results[-1] += parsed
    text = ""
    for i, chunk in enumerate(results):
        key = f"{prefix}_{i}"
        text += blob(key, chunk)
        text += f"@export_abi\npub fn test_forma_{key.lower()}() -> bool:\n\treturn {function}(FORMA_{key})\n"
    return text
