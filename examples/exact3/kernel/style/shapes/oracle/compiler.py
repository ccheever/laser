"""Read the revision from the executable, including in an exported source tree."""
import os
import re


def revision(version):
    match = re.search(r"\bgit=([0-9a-f]{40})\b", version)
    assert match, version
    expected = os.environ.get("K_PIN") or os.environ["LASER_PIN"]
    assert match[1] == expected, (match[1], expected)
    return match[1]
