from pathlib import Path
import os, re,hashlib

def source():
    # Join only the sibling entry points used here, unchanged. The lead
    # supplies the full events module once in the combined compilation.
    siblings=Path(os.environ.get('WEB_SIBLINGS','..'))
    parts=[Path('vendor/base/'+name+'.lsrk').read_text() for name in ['text','codec']]
    parts.append((siblings/'events/bytes.lsrk').read_text())
    events=(siblings/"events/events.lsrk").read_text()
    parts.append(events[events.index("@export_abi"):events.index("pub fn web_events_row")])
    edits=(siblings/'events/edits.lsrk').read_text()
    parts.append(edits[edits.index('@export_abi'):edits.index('@export_abi',edits.index('@export_abi')+1)])
    parts.append((siblings/"events/diagnostic.lsrk").read_text().replace('from "text.lsrk" import base_scalar',""))
    parts.append("@export_abi\n"+edits[edits.index("pub fn web_events_hook_error"):edits.index("@export_abi",edits.index("pub fn web_events_hook_error"))])
    cold=(siblings/'hooks/cold.lsrk').read_text()
    parts.append(cold[:cold.index('fn web_hooks_choice_values(')])
    for file,first in [('bindings/queries.lsrk','fn web_bindings_writes('),
                       ('draw/projection.lsrk','@export_abi\npub fn web_draw_codes('),
                       ('timers/clock.lsrk','@export_abi\npub fn web_clock_enabled(')]:
        body=(siblings/file).read_text()
        start=body.index(first)
        end=body.index('\n\n',body.index('pub fn ',start))
        parts.append(body[start:end])
    # Marker-based slicing must not silently select different implementations.
    shared='\n'.join(parts[2:])+'\n'+(siblings/'types.lsrk').read_text()
    digest=hashlib.sha256(shared.encode()).hexdigest()
    assert digest==Path('oracle/providers.sha256').read_text().strip(),digest
    for name in Path('order').read_text().splitlines():
        if name.startswith('state/'): continue
        if name.startswith('vendor/plan/') or not name.startswith('vendor/') and name!='live_reader.lsrk':
            parts.append(Path(name).read_text())
    import shutil
    for path in Path("state").glob("*.lsrk"):
        shutil.copy(path,Path(os.environ['TMPDIR'])/path.name)
    shutil.copy(siblings/'types.lsrk',Path(os.environ['TMPDIR'])/'types.lsrk')
    lines='\n'.join(parts).splitlines()
    return '\n'.join(sorted(lines,key=lambda line:not line.startswith('from ')))+'\n'

if __name__=='__main__':
    (Path(os.environ['TMPDIR'])/'publication.lsrk').write_text(source())
