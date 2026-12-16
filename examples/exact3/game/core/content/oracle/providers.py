"""Resolve Content's shared dependencies before stripping sibling imports."""
from pathlib import Path
import re
import sys

group = Path(__file__).resolve().parents[1]
core = group.parent
sys.path.insert(0, str(core / 'oracle'))
from base.wire_provider import source
from base.pubshape_provider import source as pubshape
from base.save_provider import source as saves
from base.capture_provider import source as capture
from base.recording_provider import source as recorder
from shared import directory, internal, with_meter


def paths(owner, manifest='join'):
    return [owner / name for name in (owner / manifest).read_text().splitlines()
            if name and not name.startswith('#')]


def declarations(text):
    return re.findall(r'^(?:pub )?(?:fn|const|record|sum|owner) (\w+)', text, re.M)


def providers():
    snapshots = core.parents[1] / 'base/snapshot'
    newest = max((d for d in snapshots.iterdir() if d.name.isdigit()), key=lambda d: int(d.name))
    for file in sorted((core / 'vendor/base').glob('*.lsrk')):
        assert file.read_bytes() == (newest / file.name).read_bytes(), file
        print(file.name, 'matches base', newest.name, file=sys.stderr)
    base = paths(core, 'base/join') + paths(core, 'base/data.join')
    local = [p for owner in ('delivery', 'schema', 'world')
             for p in paths(core / owner) if p not in base]
    exports = paths(directory)
    # Pull in a shared file only when this join uses a declaration from
    # it. Other groups can add providers without adding their entire game.
    needed = set()
    for path in local + paths(group):
        needed.update(re.findall(r'\w+', re.sub(r'//.*', '', path.read_text())))
    chosen = set()
    while True:
        before = len(chosen)
        for path in exports:
            if path not in chosen and needed.intersection(re.findall(r"^pub (?:fn|record) (\w+)", path.read_text(), re.M)):
                chosen.add(path)
                needed.update(re.findall(r'\w+', re.sub(r'//.*', '', path.read_text())))
        if len(chosen) == before:
            break
    sources = [p.read_text() for p in base]
    # The single-file build needs the executable wire projection too.
    # The shared argwire sibling imports gd_describe from data_codec.
    sources.append(source(core, False))
    if directory/'recording.lsrk' in chosen:
        # GcEntity already comes from types.lsrk in base/join.
        ops = recorder(core).replace('pub fn ', 'fn ').replace('pub record ', 'record ')
        entity = re.search(r'^record GcEntity:.*\n(?:\t.*\n)+', ops, re.M)[0]
        assert entity in ''.join(sources)
        sources.append(ops.replace(entity, ''))
    if directory/'parsed.lsrk' in chosen:
        # The base already owns block decompression and Game Data.
        ops = saves(core)
        sources.append(ops[ops.index('record GcSavesHead:'):].replace('pub fn ', 'fn ').replace('pub record ', 'record '))
    if directory/'capture.lsrk' in chosen:
        ops = re.sub(r'^from .*\n', '', capture(core), flags=re.M)
        sources.append(ops.replace('pub fn ', 'fn ').replace('pub record ', 'record '))
    if directory/"pubshape.lsrk" in chosen:
        ops = re.sub(r"^from .*\n", "", pubshape(core), flags=re.M)
        sources.append(ops.replace("pub fn ", "fn ").replace("pub record ", "record "))
    sources.extend(internal(p) for p in exports if p in chosen)
    for path in local:
        body = path.read_text()
        if path == core / 'world/vendor/game/store/types.lsrk' and directory/'meter.lsrk' in chosen:
            body = with_meter(body)
        sources.append(body)
    result = ''.join(sources)
    symbols = declarations(result)
    assert len(symbols) == len(set(symbols)), sorted({n for n in symbols if symbols.count(n)>1})
    for name in ('GsPresentWork','gd_describe','gc_wire_decode','gc_calls_setup','gc_game_register_shape'):
        assert symbols.count(name) == 1, name
    print('Content shared providers:', *(p.stem for p in exports if p in chosen), file=sys.stderr)
    return result


if __name__ == '__main__':
    print(providers(), end='')
