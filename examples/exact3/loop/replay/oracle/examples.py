from pathlib import Path
import json, shutil

def harvest(c, keep=False):
    p=c.work/'examples'
    p.mkdir(exist_ok=True)
    for path in c.tree.iterdir():
        if path.name not in ('.git','loop','target') and not (p/path.name).is_symlink():
            (p/path.name).symlink_to(path)
    if (p/'loop').exists():
        shutil.rmtree(p/'loop')
    shutil.copytree(c.tree/'loop',p/'loop',copy_function=shutil.copy)
    with (p/'loop/src/hourly/timings.rs').open('a') as f:
        f.write('\n'+Path('oracle/examples.rs').read_text())
    dest=c.work/'examples.json'
    log=c.run(c.cargo+['lo_replay_examples'],cwd=p,REPLAY_EXAMPLES=str(dest))
    assert '1 passed; 0 failed' in log
    (c.work/'examples.log').write_text(log)
    rows=json.loads(dest.read_text())
    data=''.join(json.dumps(r,ensure_ascii=False,separators=(',',':'))+'\n' for r in rows)
    path=Path('oracle/examples.jsonl')
    if keep:
        path.write_text(data)
    else:
        assert path.read_text()==data
    return len(rows)

if __name__=='__main__':
    import check
    print(harvest(check,True))


def generate():
    from vectors import literal
    yield 'from "replay.lsrk" import lo_replay_paths, lo_replay_early_target, lo_replay_parse, lo_replay_lookup'
    for i,line in enumerate(Path('oracle/examples.jsonl').read_text().splitlines()):
        tag,s,x,*rest=json.loads(line)
        yield f'pub fn test_lo_replay_example_{i}() -> bool:'
        yield '\tfacets no_gc, fuel'
        if tag=='paths':
            yield f'\treturn lo_replay_paths(path: {literal(s.encode())})=={x}'
        elif tag=='early_target':
            yield '\tvar dst: FixedArray[u8,64]=fixed_new()'
            yield f'\tif not lo_replay_early_target(slot: {s},edit dst: dst.as_mut_slice()): return false'
            yield f'\treturn dst.as_slice().eq_at(0,b"{x}")'
        else:
            assert tag=='parse'
            yield f'\tvar dst: FixedArray[u8,{max(len(s.encode()),1)}]=fixed_new()'
            yield '\tvar rows: FixedArray[u64,40]=fixed_new()'
            yield '\tvar slots: FixedArray[u64,24]=fixed_new()'
            yield '\tvar pos: FixedArray[u32,4]=fixed_new()'
            yield f'\tlet code=lo_replay_parse(text: {literal(s.encode())},narrow: false,edit bytes: dst.as_mut_slice(),edit rows: rows.as_mut_slice(),edit slots: slots.as_mut_slice(),edit progress: pos.as_mut_slice())'
            yield f'\tif pos[0]!={x}: return false'
            if 'Err' in rest[0]:
                reason=rest[0]['Err']
                if 'record finite' in reason:
                    yield '\treturn code=='+('51' if 'build_seconds' in reason else '50')
                else:
                    yield '\treturn code>=16'
                continue
            got=rest[0]['Ok']
            yield f'\tif code!=0 or pos[1]!={len(got)}: return false'
            for j,(name,prep,a,b,kind) in enumerate(got):
                yield f'\tlet i{j}=as_u32(slots[{3*j}])'
                t=literal((prep or '').encode())
                yield f'\tif lo_replay_lookup(text: dst.as_slice().take(pos[2]),rows: rows.as_slice(),slots: slots.as_slice().take(pos[1]*3),command: {literal(name.encode())},prepare: {t},present: {json.dumps(prep is not None)})!=i{j}: return false'
                yield f'\tif rows[i{j}*5+2]!={a} or rows[i{j}*5+3]!={b} or rows[i{j}*5+4]!={kind}: return false'
            yield '\treturn true'
