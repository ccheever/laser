from pathlib import Path
here = Path(__file__).parent
world = here.parents[1]
parts = ('../types','../vendor/game/data/text','../vendor/game/data/digest','resources',
         'access','hash_plan','string_resources')
src = ''.join((world/(part+'.lsrk')).read_text() for part in parts)
driver = src + (here/'replay.lsrk').read_text()
Path('driver.lsrk').write_text(driver)
raw = ''.join('\\x%02x'%i for i in Path('resources.bin').read_bytes())
Path('tests.lsrk').write_text(driver + (here/'limits.lsrk').read_text() + f'''
pub fn test_gc_str_resource_cases() -> bool:
	facets no_gc, fuel
	return gc_str_resource_replay(b"{raw}")==0
''')
Path('sample.lsrk').write_text(src + (here/'sample.lsrk').read_text())
