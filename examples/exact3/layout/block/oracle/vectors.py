"""Replay each operation in a fresh owner for each complete session."""
import re
from pathlib import Path
import struct

tags = {b'add': (1, 6), b'query': (2, 12), b'edge': (3, 4), b'next': (4, 3), b'free': (5, 8)}


def encode(row):
    op, *words = row.split()
    tag, n = tags[op]
    return struct.pack(f"<B{n}i", tag, *map(int, words))


def fixture(data):
    return [b''.join(map(encode, session.splitlines()))
            for session in data.split(b"reset\n") if session]


def harvest(log):
    sessions = re.findall(rb"lb-trace ([^\n]+)", log)
    assert len(sessions) == 10090
    return [b''.join(map(encode, row[:-1].split(b'|'))) for row in sessions]


def batch(sessions):
    return b''.join(struct.pack('<I', len(row)) + row for row in sessions)


def tests(sessions, n=1):
    code = Path("oracle/replay.lsrk").read_text()
    for i in range(0, len(sessions), n):
        raw = batch(sessions[i:i+n])
        lit = ''.join(f'\\x{b:02x}' for b in raw)
        code += f'pub fn test_lb_session_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn lb_batch(b"{lit}")\n'
    return code
