from pathlib import Path
import os, re

def source():
    # Join only the sibling entry points used here, unchanged. The lead
    # supplies the full events module once in the combined compilation.
    siblings=Path(os.environ.get('WEB_SIBLINGS','..'))
    parts=[Path('vendor/base/'+name+'.lsrk').read_text() for name in ['text','codec']]
    parts.append((siblings/'events/bytes.lsrk').read_text())
    edits=(siblings/'events/edits.lsrk').read_text()
    parts.append(edits[edits.index('@export_abi'):edits.index('@export_abi',edits.index('@export_abi')+1)])
    parts.append((siblings/"events/diagnostic.lsrk").read_text().replace('from "text.lsrk" import base_scalar',""))
    parts.append("@export_abi\n"+edits[edits.index("pub fn web_events_hook_error"):edits.index("@export_abi",edits.index("pub fn web_events_hook_error"))])
    for name in Path('order').read_text().splitlines():
        if not name.startswith('vendor/') and name!='live_reader.lsrk':
            parts.append(Path(name).read_text())
    return '\n'.join(parts)

if __name__=='__main__':
    (Path(os.environ['TMPDIR'])/'publication.lsrk').write_text(source())
