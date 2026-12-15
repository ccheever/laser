"""Replace public function bodies only, leaving every test file intact."""
from pathlib import Path
for name,replacements in {
 'lib':{'read':'read(files)','read_numbered_directory':'numbered(files)'},
 'native':{'read_native':'native(partition,selector,files,0)',
 'read_native_synced':'native(partition,selector,files,1)',
 'read_native_moving':'moving(partition,selector,attempts,now)',
 'native_log_end':'end(store,file,from,b)','native_directory':'directory(partition,selector)',
 'native_head':'head(selector,slots)'}
}.items():
 path=Path('reader/src/'+name+'.rs')
 text=path.read_text()
 for fn,body in replacements.items():
  begin=text.index('{',text.index('pub fn '+fn+'('))
  end=text.index('\n}',begin)
  text=text[:begin+1]+'\n    crate::adapter::'+body+text[end:]
 path.write_text(text)
import sys
if sys.argv[1]=='seeded':
 path=Path('reader/src/lib.rs')
 text=path.read_text()
 begin=text.index('{',text.index('pub(crate) fn read_seeded('))
 end=text.index('\n}',begin)
 path.write_text(text[:begin+1]+'\n    adapter::seeded(files,seed as u32)'+text[end:])
 path=Path('reader/src/adapter.rs')
 text=path.read_text()
 helper=text[text.index('pub(super) fn read('):text.index('type Image')]
 path.write_text(text+helper.replace('fn read(files: &Files)','fn seeded(files: &Files, seed: u32)').replace('kchecks::sr_read(', 'kchecks::sr_read_seeded(seed, '))
 path=Path('reader/src/native.rs')
 text=path.read_text()
 for name,call in {
  'checked':'k_ranges(files,runs,pages,listed,false,checks!=Checks::Sound)',
  'values_checked':'k_ranges(files,&[],values,&[],true,false)',
  'unpack_log':'k_chain(b,ids,from,until,chain)'
 }.items():
  begin=text.index('{',text.index('fn '+name+'('))
  end=text.index('\n}',begin)
  text=text[:begin+1]+'\n    '+call+text[end:]
 path.write_text(text+Path(__file__).with_name('private.rs').read_text())
