"""Expose the Saves parser and Core decompressor with their original layouts."""
from pathlib import Path
import sys


def source(core):
    def read(name):
        return (core/name).read_text()

    def part(name, first, last):
        src = read(name)
        return src[src.index(first):src.index(last, src.index(first))]

    sections = [
        part('types.lsrk', 'const GC_BLOCK_OK:', '// History owns'),
        part('base/chance.lsrk', 'const GC_CHANCE_ID:', '\n\n'),
        part('base/lz.lsrk', 'const GC_LZ_MIN_BYTES:', 'fn gc_lz_hash('),
        read('base/lz_decode.lsrk'),
    ]
    sections.extend(read(name) for name in read('base/join').splitlines()
                    if name.startswith('vendor/game/data/current/'))
    sections.extend(read(name) for name in read('base/data.join').splitlines()
                    if name.startswith('delivery/'))
    sections.extend([
        read('saves/head.lsrk'),
        part('saves/plan.lsrk', 'pub fn gc_saves_name(', '\n\n'),
        read('saves/parse.lsrk'),
    ])
    text = '\n'.join(sections).replace('@export_abi\n', '').replace('pub fn ', 'fn ')
    for name in ('GcSavesParsed', 'GcBlockResult'):
        assert text.count('record ' + name + ':') == 1
        text = text.replace('record ' + name + ':', 'pub record ' + name + ':')
    for name in ('gc_saves_parse', 'gc_lz_decompress'):
        assert text.count('fn ' + name + '(') == 1
        text = text.replace('fn ' + name + '(', 'pub fn ' + name + '(')
    return text


if __name__ == '__main__':
    Path('save_parser.lsrk').write_text(source(Path(sys.argv[1])))
