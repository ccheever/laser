"""Compare the local handler roster with the vendored event provider."""
from pathlib import Path
import os, subprocess, tempfile
from join import join
src=join()
for item in ['algebra/support','algebra/escape','algebra/ids','events/roster','events/payload','events/message']:
    p=Path('vendor/types')/(item+'.lsrk')
    upstream=Path('../types')/(item+'.lsrk')
    if upstream.is_file():
        assert p.read_bytes()==upstream.read_bytes(), item
    src+='\n'+p.read_text().expandtabs(2)
src+="""
pub fn test_handler_roster() -> bool:
  facets no_gc, fuel
  if base_compare(a: CA_HANDLERS, b: CT_EV_HANDLERS)!=0: return false
  var p: FixedArray[u32, 2]=fixed_new()
  p[1]=1
  var dst: FixedArray[u8, 64]=fixed_new()
  var start: u32=0
  let names=CA_HANDLERS
  for i in 0..<(names.len+1):
    if i==names.len or names[i]==124:
      let name=names.tail(start).take(i-start)
      let r=ct_ev_handler(p: p.as_slice(), a: name, b: b"", c: b"", d: b"", edit dst: dst.as_mut_slice())
      if r!=0x100000000: return false
      start=i+1
  return true
"""
with tempfile.TemporaryDirectory(dir=os.environ['LASER_CACHE_DIR']) as work:
    (Path(work)/'roster.lsrk').write_text(src)
    subprocess.run([os.environ['LASER'], 'test', 'roster.lsrk', '--target=native64'],
                   check=True, cwd=work)
