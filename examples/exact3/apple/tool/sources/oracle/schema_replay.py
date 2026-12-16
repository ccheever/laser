"""Replay every image delta produced by the unmodified schema test."""
from pathlib import Path
import json
import struct
from probes import compare,work,lit,stats,env

def replay(folder,flags,libs,run,extern,tests,full):
    path=folder/'capture.rs'
    path.write_text(Path(__file__).with_name('capture.rs').read_text().replace('"schema.rs"',f'"{tests}/schema.rs"'))
    exe=folder/'capture'
    run(*flags,path,*extern(libs,'exact_scene_images serde_json'),'-o',exe)
    ids,*rows=map(json.loads,run(exe).splitlines())
    assert len(rows)==61
    fields='node fit extend tint light dark symbol_ink symbol_rendering palette_count'.split()
    fields+=[f'palette_{i}_{slot}' for i in range(1,4) for slot in ('light','dark','role')]
    def pack(style):
        if style is None: return b''
        assert set(style)==set(fields)
        return struct.pack('<18I',*(style[k] for k in fields))
    def k(data):
        return lit(data.hex() or '-')
    pool=bytearray([0])
    checks=[]
    for step in rows:
        base=len(pool)
        pool.extend(step['bytes'])
        pos=0
        if step['styles']:
            pos=len(pool)
            pool.extend(pack(step['styles'][0]))
        offset=count=0
        if step['images']:
            image,=step['images']
            offset,count=image['source_offset'],image['source_count']
            assert count>0
        removed=b''.join(struct.pack('<IQ',v['table'],v['key']) for v in step['remove'])
        whole=str(bool(step['whole'])).lower()
        checks.extend([f'if not at_sources_fixture_apply(edit rows: held.as_mut_slice(), whole: {whole}, removed: {k(removed)}, source_id: {ids[0]}, style_id: {ids[1]}, base: {base}, start: {offset}, count: {count}, style: {pos}): return false',
                    f'if not at_sources_fixture_same(row: held[0].source, pool:, expected: {k(step["source"].encode())}): return false',
                    f'if not at_sources_fixture_same(row: held[0].style, pool:, expected: {k(pack(step["style"]))}): return false'])
    body='\n\t'.join(checks)
    suite=f'''@export_abi
pub fn test_at_sources_all_schema_revisions() -> bool:
	var held: FixedArray[AtSourceSnapshot, 1]=fixed_new()
	let pool={k(pool)}
	{body}
	return true
'''
    source=Path(__file__).with_name('schema_state.lsrk')
    suite+=Path(__file__).with_name('schema_controls.lsrk').read_text()
    compare('schema',source.read_text()+'\n'+suite)
    result=dict(revisions=len(rows),**stats['schema'],commands=stats['commands'])
    if full:
        import fast
        result['survey']=fast.run(work,env,source,suite)
    return result
