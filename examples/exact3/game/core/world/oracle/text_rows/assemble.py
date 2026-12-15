"""Compile the same string owner for the differential, Pilot and Wasm runs."""
from pathlib import Path
here = Path(__file__).parent
world = here.parents[1]
parts = ('../types', '../vendor/game/data/text', 'vendor/game/store/types',
         'vendor/game/store/store/allocator', 'vendor/game/store/save/staged',
         'world', 'staged', 'transform', 'columns', 'fixed_rows', 'text_rows')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
multi = src
for name in ['world_despawn','world_release_breaks','staging_entity','staging_cancel',
             'strings_open','strings_stage','fixed_commit','strings_get','strings_reason']:
    needle = f'\nfn gc_{name}('
    assert multi.count(needle) == 1, name
    multi = multi.replace(needle,f'\n@export_abi\npub fn gc_{name}(')
Path('multi.lsrk').write_text(multi)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
raw = ''.join('\\x%02x'%i for i in Path('rows.bin').read_bytes())
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_strings_rows() -> bool:
	facets no_gc, fuel
	return gc_strings_replay(b"{raw}")==0
''')
