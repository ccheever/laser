from pathlib import Path
import shutil

def sources(d):
    schema_debug(d)
    for f in [*Path('vendor/base/007').glob('*.lsrk'), *Path('.').glob('*.lsrk')]:
        shutil.copy(f,d/f.name)
    order='records report unicode text words tokens number lex analysis output context policy lib'.split()
    joined=Path('vendor/base/007/text.lsrk').read_text().expandtabs(2)+'\n'
    joined+='\n'.join((Path('vendor/admit')/(name+'.lsrk')).read_text() for name in order)
    (d/'admit.lsrk').write_text(joined)

def schema_debug(d):
    schema=Path('vendor/schema')
    wire=(schema/'wire.lsrk').read_text()
    put=wire[wire.index('fn ms_put('):wire.index('fn ms_error(')]
    parts=['from "text.lsrk" import base_scalar',
           (schema/'rows.lsrk').read_text().splitlines()[2],
           Path('vendor/base/007/codec.lsrk').read_text().splitlines()[0],
           put,(schema/'unicode.lsrk').read_text(),(schema/'debug.lsrk').read_text(),
           '''pub fn ts_debug(v:Slice[u8],at:u32,edit dst:Slice[u8])->u32:
  facets no_gc, fuel
  var n=at
  if not ms_debug(edit dst:,edit n:,v:): return 0xffffffff
  return n
''']
    (d/'schema_debug.lsrk').write_text('\n'.join(parts).expandtabs(2))
