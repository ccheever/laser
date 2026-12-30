"""Create a private compiler copy with one conservative internal parameter trial.

@ref LLP 0068.036.003#one-word-records-and-the-existing-register-rfc — no normal ABI change.
"""
from pathlib import Path
import shutil

ROOT = Path(__file__).resolve().parents[2]

HELPER = '''"""Scratch-only pure-leaf eligibility; no new source acceptance rules."""
def wrapper(g, t):
    if not isinstance(t, tuple) or t[0] != "struct" or g.owns(t):
        return False
    fields = g.fields(t)
    return len(fields) == 1 and fields[0][1] in ("u32", "u64") and g.size(t) in (4, 8)

def pure(e):
    if not isinstance(e, tuple) or not e:
        return False
    if e[0] in ("name", "num"):
        return True
    if e[0] == "dot":
        return pure(e[2])
    if e[0] == "at":
        return pure(e[2]) and pure(e[3])
    if e[0] == "bin" and e[2] in ("+%", "-%", "*%", "&", "|", "^"):
        return pure(e[3]) and pure(e[4])
    return False

def eligible(g, d):
    if d[0] != "fn" or d[6:] == ("inline",) or d[4] not in ("u32", "u64"):
        return False
    if d[2] in g.raw or d[2] in g.fast or d[2] in g.asm:
        return False
    if len(d[5]) != 1 or d[5][0][0] != "return" or not pure(d[5][0][2]):
        return False
    params = g.params(d)
    if any(mode != "read" or g.owns(t) or not (t in ("u32", "u64") if isinstance(t, str) else t[0] == "struct" and g.size(t) is not None) for mode, _, t in params):
        return False
    return any(wrapper(g, t) for _, _, t in params)

def by_value(g, d, name, t):
    return wrapper(g, t) and eligible(g, d)
'''


def replace_once(text, old, new):
    if text.count(old) != 1:
        raise ValueError('scratch compiler anchor changed; refuse ambiguous patch')
    return text.replace(old, new)


def prepare(folder):
    target = Path(folder) / 'r'
    shutil.copytree(ROOT / 'r', target, ignore=shutil.ignore_patterns('__pycache__', '.lake'))
    built = ROOT / 'r/blocks/.lake'
    if built.exists():
        (target / 'blocks/.lake').symlink_to(built, target_is_directory=True)
    (target / 'typed_abi.py').write_text(HELPER)
    program = target / 'program.py'
    text = program.read_text()
    text = replace_once(text,
        '            place = mode != "read" and not loan(t) or not self.small(t)\n',
        '            place = mode != "read" and not loan(t) or not self.small(t)\n'
        '            from typed_abi import by_value\n'
        '            if by_value(self, d, n, t): place = False\n')
    program.write_text(text)
    body = target / 'body.py'
    text = body.read_text()
    text = replace_once(text,
        '            place = mode != "read" and not loan(t) or not program.small(t)\n',
        '            place = mode != "read" and not loan(t) or not program.small(t)\n'
        '            from typed_abi import by_value\n'
        '            if by_value(program, d, n, t): place = False\n')
    text = replace_once(text,
        '        for (_, _, t), (_, c, _) in zip(params, got):\n',
        '        for (mode, n, t), (_, c, _) in zip(params, got):\n')
    # Keep argument construction, overlap checks, later-argument mutation checks
    # and evaluation ordering intact. Snapshot only at the final C call edge.
    old = '            else:\n                texts.append(c)\n        for i in range(1, len(params) if d[0] != "extern" else 0):'
    new = ('            else:\n                from typed_abi import by_value\n'
           '                texts.append(f"*({c})" if by_value(g, d, n, t) else c)\n'
           '        for i in range(1, len(params) if d[0] != "extern" else 0):')
    text = replace_once(text, old, new)
    body.write_text(text)
    return target
