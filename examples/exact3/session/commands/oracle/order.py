"""Only the explicitly concurrent pair may exchange start order."""
import copy
import json
from pathlib import Path
from integration import publication


def controls():
    original = list(map(json.loads, Path("oracle/notes_cli.jsonl").read_text().splitlines()))

    def matches(rows):
        try:
            ordered, _ = publication(rows)
            return ordered == original
        except AssertionError:
            return False

    assert matches(original)
    refused = 0
    for i, row in enumerate(original):
        if row[0][0] != "wait" or "20000" not in row[0]:
            continue
        swapped = copy.deepcopy(original)
        swapped[i-1], swapped[i] = swapped[i], swapped[i-1]
        assert matches(swapped)
        for j in (i-1, i):
            for key, value in [(1, "findings"), (2, "9"), (3, ["wrong"]), (4, {"url": "changed"})]:
                changed = copy.deepcopy(swapped)
                changed[j][key] = value
                assert not matches(changed)
                refused += 1
            assert not matches(swapped[:j] + swapped[j+1:])
            assert not matches(swapped[:j] + swapped[j:j+1] + swapped[j:])
            refused += 2
        swapped[i-2], swapped[i-1] = swapped[i-1], swapped[i-2]
        assert not matches(swapped)
        refused += 1
    assert refused == 78
    print(refused, "transcript mutations rejected")


if __name__ == "__main__":
    controls()
