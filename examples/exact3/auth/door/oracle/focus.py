"""Select a file's replay cases by following K calls through private helpers."""
import re
from pathlib import Path

FN = re.compile(r'(?m)^(?:pub )?fn (\w+)\(')
TEST = re.compile(r'(?m)^pub fn (test_\w+)\(.*\n(?:\t.*\n|\n)*')


def focused(suite, unit):
    matches = list(FN.finditer(suite))
    targets = set(FN.findall(unit))
    assert targets
    graph = {}
    for i, start in enumerate(matches):
        end = matches[i+1].start() if i+1 < len(matches) else len(suite)
        graph[start[1]] = set(re.findall(r'\b(\w+)\(', suite[start.end():end]))
    assert targets <= graph.keys()
    while True:
        more = {f for f, calls in graph.items() if calls & targets} - targets
        if not more:
            break
        targets.update(more)
    selected = TEST.sub(lambda m: m[0] if m[1] in targets else '', suite)
    names = {f for f in targets if f.startswith('test_')}
    assert names and names == set(TEST.findall(selected)), names
    return selected
