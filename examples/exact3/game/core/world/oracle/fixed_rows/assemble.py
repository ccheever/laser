"""Use the production bodies in both the generated and recorded checks."""
from pathlib import Path
here = Path(__file__).parent
world = here.parents[1]
parts = ('../types', '../vendor/game/data/text', 'vendor/game/store/types',
         'vendor/game/store/store/allocator', 'vendor/game/store/save/staged',
         'world', 'staged', 'transform', 'columns', 'fixed_rows')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
for name in ['world_despawn','world_release_breaks','staging_entity','staging_cancel',
             'fixed_open','fixed_stage','fixed_commit','fixed_get']:
    needle = f'\nfn gc_{name}('
    assert src.count(needle) == 1, name
    src = src.replace(needle,f'\n@export_abi\npub fn gc_{name}(')
Path('multi.lsrk').write_text(src)
raw = ''.join('\\x%02x'%i for i in Path('rows.bin').read_bytes())
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text()+f'''
pub fn test_gc_fixed_rows() -> bool:
	facets no_gc, fuel
	return gc_fixed_replay(b"{raw}")==0
''')
