# Replace the OS endpoints in two scratch copies. Keep the pinned readers,
# formatters, dispatch, ring and HTTP implementation intact. The other
# suites exercise the real foreign types, file system and Unix sockets.
def replace_once(text,before,after):
    assert text.count(before)==1,before
    return text.replace(before,after)

for name,directory in [('original',src/'src'),('port',adapter)]:
    body=(directory/'lib.rs').read_text()
    body=replace_once(body,'use exact_linux::{Answer, Calls, Picture};',
                      'use exact_linux::Picture; use crate::fixture::{Answer,Calls};')
    body=replace_once(body,'std::fs::read_to_string(', 'crate::fixture::read(')
    body=replace_once(body,'pub mod flipper;',f'#[path="{name}_flipper.rs"] pub mod flipper;')
    socket=(directory/'flipper.rs').read_text()
    if name=='original':
        body+=Path('oracle/sample.rs').read_text()
        socket=replace_once(socket,'use std::os::unix::net::UnixStream;', 'use crate::fixture::UnixStream;')
    else:
        socket='use crate::fixture::UnixStream;\n'+replace_once(socket,'    os::unix::net::UnixStream,','')
    (work/(name+'.rs')).write_text(body)
    (work/(name+'_flipper.rs')).write_text(socket)
(work/'generated.rs').write_bytes(Path('oracle/generated.rs').read_bytes())
traced_rust('panel_call','generated','generated.rs',link=True)
data['generated']={}
data['float_cases']={}
for line in run('./generated').splitlines():
    entry,*counts=line.split()
    if entry.startswith('float_'):
        n,=map(int,counts)
        assert n>0
        data['float_cases'][entry]=n
        continue
    data['generated'][entry]=list(map(int,counts))
    assert sum(data['generated'][entry])>=1_000_000
assert data['generated']
assert set(data['float_cases'])=={'float_files','float_history'}
reject_substitution('generated','panel_call')
for entry in ('panel_call','panel_dimensions','panel_file','panel_read','panel_stats',
              'panel_slot','panel_picture','panel_host','panel_message','panel_encode',
              'panel_field','panel_request','panel_reply','panel_post','panel_callback'):
    reject(entry,'generated')
