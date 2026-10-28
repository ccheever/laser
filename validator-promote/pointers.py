#!/usr/bin/env python3
"""Propose frame-pointer origins on the fixed, return-matched source graph.

@ref LLP 0002.003#118-s4-the-route — validate borrowed pointer origins independently of liveness.
This only proposes proof data; it changes no image, allocation, or pass.
"""
import collections
import json
from pathlib import Path
import re

RAW = Path(__file__).resolve().parent / 'raw/promote'


def export():
    contexts = json.loads((RAW / 'context.json').read_text())
    certificate = json.loads((RAW / 'certificate.json').read_text())
    constants = json.loads((RAW / 'definedness.json').read_text())['rows']
    taken = json.loads((RAW / 'refined.json').read_text())['taken']
    source = {node['pc']//4: node for node in certificate['nodes']}
    rows = {(row['context'], row['index']): row for row in contexts['rows']}
    known = {key: None for key in rows}
    pending = collections.deque()

    def merge(key, incoming):
        previous = known[key]
        result = dict(incoming) if previous is None else {
            key: value for key, value in previous.items() if incoming.get(key) == value}
        if previous != result:
            known[key] = result
            pending.append(key)

    merge((0, 0), {6: 0})
    iterations = 0
    while pending:
        key = pending.popleft()
        iterations += 1
        row = rows[key]
        state = dict(known[key])
        node = source[key[1]]
        text = node['text']
        private = re.fullmatch(r'(ldr|str) x(\d+), \[x6(?:, #(0x[0-9a-f]+|\d+))?\]', text)
        move = re.fullmatch(r'mov x(\d+), x(\d+)', text)
        generate = re.fullmatch(r'add x(\d+), x6, x(\d+)', text)
        if private:
            slot = 100000 + (int(private[3], 0) if private[3] else 0)
            register = int(private[2])
            destination, input_ = (register, slot) if private[1] == 'ldr' else (slot, register)
            if input_ in state:
                state[destination] = state[input_]
            else:
                state.pop(destination, None)
        elif move:
            destination, input_ = map(int, move.groups())
            if input_ in state:
                state[destination] = state[input_]
            else:
                state.pop(destination, None)
        elif generate:
            destination, input_ = map(int, generate.groups())
            literal = dict(constants[key[1]]['constants']).get(input_)
            assert literal is not None
            state[destination] = literal
        elif node['call']:
            state.pop(30, None)
        else:
            for destination in node['definitions']:
                if destination < 100000:
                    state.pop(destination, None)
        for next_ in row['successors']:
            merge(tuple(next_), state)

    output, failures = [], []
    for key in sorted(rows):
        state = known[key]
        text = source[key[1]]['text']
        if state is not None and '[x16]' in text:
            if state.get(16) not in taken:
                failures.append(dict(key=key, text=text, actual=state.get(16)))
        if state is not None:
            for location in state:
                if location >= 100000:
                    assert location-100000 not in taken
                    assert (location-100000) % 8 == 0 and location-100000+8 <= 25904
        output.append(dict(context=key[0], index=key[1], reachable=state is not None,
            known=sorted((state or {}).items())))
    result = dict(rows=output, iterations=iterations, failures=failures)
    (RAW / 'pointers.json').write_text(json.dumps(result, indent=2)+'\n')
    summary = dict(rows=len(output), reachable=sum(row['reachable'] for row in output),
        maximumFacts=max(len(row['known']) for row in output), iterations=iterations,
        borrowedContexts=sum(row['reachable'] and '[x16]' in source[row['index']]['text'] for row in output),
        failures=failures)
    (RAW / 'pointers-summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(json.dumps(summary, indent=2))
    assert not failures


if __name__ == '__main__':
    export()
