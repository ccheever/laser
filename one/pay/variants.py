"""Materialize a disposable full reader and one common measurement entry."""
from pathlib import Path
import argparse
import shutil

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
STD = ROOT / 'one/json/std'
LASER = ROOT / 'r/laser.py'
NAMES = ('manual', 'scalar', 'checked16', 'checked32', 'badblock', 'giveup')
COPY = r"""fn copy_segment(edit to: u8[+], text: u8[], at: u32, stop: u32):
	needs at <= stop and stop <= text.len
	needs each c in text[at..<stop]: c != '"' and c != '\\' and c >= 32
	needs stop == text.len or text[stop] == '"' or text[stop] == '\\' or text[stop] < 32
	to.add_all(text[at..<stop])

"""
PROBE = """
// Measurement edge only; incumbent search body is unchanged.
pub fn probe(text: u8[], start: u32) -> u32:
	if start > text.len: return text.len
	return plain_end(text, start)
"""

# @ref LLP 0068.037.000.001#admission — preserve both early returns when trying two vectors.
def block(name):
    if name in ('manual', 'scalar'):
        return ''
    width = 32 if name == 'checked32' else 16
    out = f'fast find {width}:\n'
    if name == 'giveup':
        out += "\tassert text[i] != '!'\n"
    for offset in range(0, width, 16):
        suffix, pos = ('', 'i') if not offset else ('2', 'i + 16')
        out += f"""	let v{suffix} = u8x16(text[{pos}..+16])
	let hit{suffix} = v{suffix}.eq(u8x16('"')) | v{suffix}.eq(u8x16('\\\\')) | v{suffix}.lt(u8x16(32))
	if hit{suffix}.any(): return {pos} + hit{suffix}.first()
"""
    return out.replace('lt(u8x16(32))', 'lt(u8x16(31))') if name == 'badblock' else out


def replace(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f'expected one occurrence of {old!r}')
    return text.replace(old, new)


def generate(dest, name):
    """Only create files inside an empty trial directory."""
    if name not in NAMES:
        raise ValueError(name)
    dest = Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    if any(dest.iterdir()):
        raise ValueError(f'expected an empty directory at {dest}')
    for file in STD.glob('*.lsr'):
        shutil.copyfile(file, dest / file.name)
    reader = dest / 'read.lsr'
    public = dest / 'json.lsr'
    edge = PROBE
    if name != 'manual':
        body = reader.read_text()
        start = body.index('fn plain_end(')
        body = body[:start] + body[body.index('record Got:', start):]
        body = replace(body, 'use doc\n', 'use doc\nuse scanner\n')
        body = replace(body, 'let stop = plain_end(text, at)', 'let stop = segment(text, at)')
        body = replace(body, 'fn string(', COPY + 'fn string(')
        body = replace(body, '\t\tlet stop = segment(text, at)', '\t\tkeep at <= text.len\n\t\tlet stop = segment(text, at)')
        body = replace(body, 'to.add_all(text[at..<stop])\n\t\tmatch peek(text, stop):',
                       'copy_segment(edit to, text, at, stop)\n\t\tmatch peek(text, stop):')
        reader.write_text(body)
        for module in (public, dest / 'write.lsr'):
            module.write_text(replace(module.read_text(), 'use read\n', 'use read\nuse scanner\n'))
        code = (HERE / 'scanner.lsr').read_text().rstrip() + '\n'
        (dest / 'scanner.lsr').write_text(code + block(name))
        edge = edge.replace('plain_end(', 'segment(')
    public.write_text(public.read_text() + edge)
    return public


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('variant', choices=NAMES)
    parser.add_argument('directory', type=Path)
    args = parser.parse_args()
    print(generate(args.directory, args.variant))
