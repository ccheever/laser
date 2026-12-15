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
