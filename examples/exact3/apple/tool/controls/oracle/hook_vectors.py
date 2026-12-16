"""The portable gate and both mutation stages share exactly these tests."""
import json
from pathlib import Path

import plan
import replay

group = Path("controls")
fixtures = group / "oracle/fixtures.jsonl"


def hooks():
    extra = [json.loads(line) for line in fixtures.read_text().splitlines()]
    rows = replay.inputs() + extra
    tests = replay.replay(rows) + (group / "oracle/limits.lsrk").read_text()
    return len(rows) + 1, tests


def tables():
    extra = [json.loads(line) for line in fixtures.read_text().splitlines()]
    count, typed = plan.fixtures()
    for row in extra:
        wire = b"".join(bytes([event]) + bytes(12) for event in row["events"])
        typed += f"\npub fn test_at_plan_{count}() -> bool:\n"
        typed += f"\treturn at_plan_fixture(wire: {replay.literal(wire)}, expected: {str(row['commit']).lower()})\n"
        count += 1
    return count, typed
