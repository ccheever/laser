"""Stage the published kernel bundle beside either consumer."""
from pathlib import Path
import re

group = Path(__file__).resolve().parents[1]

def style(work):
    header = (group/'metrics.lsrk').read_text().splitlines()[0]
    public = set(header.split(' import ')[1].split(', '))
    source = (group/'vendor/kernel/style/api.lsrk').read_text()
    # The bundle includes its own copy of the decimal reader, math and
    # motion. Expose just this consumer's imports at the native boundary.
    def select(m):
        return m[0] if m[1] in public else m[0][4:]
    body = re.sub(r'(?m)^pub (?:fn|record|sum|const) (\w+)',select,source)
    # Private record names still share the consumer's type namespace.
    body = body.replace('base_Decimal','cl_col_Decimal').replace('base_Width','cl_col_Width')
    (work/'api.lsrk').write_text(body)
    return header+'\n'

def parent(source,work):
    """Call after groups.assemble and before the lead's import_records."""
    from cli import declarations, reachable
    from join import joined
    from shared import normalized, private
    plan=group.parent/'vendor/plan/shared'
    _,live=declarations(source)
    suffix=[]
    for line in (group/'session.lsrk').read_text().splitlines():
        if not line.startswith(('from "builder.lsrk"', 'from "tables.lsrk"')):
            continue
        module=line.split('"')[1]
        text='\n'.join(joined(plan/p).expandtabs(2) for p in ('records.lsrk',module))
        roots=line.split(' import ')[1].split(', ')
        _,extra=declarations(reachable(text,roots))
        for name,body in extra.items():
            if name in live:
                if normalized(body)!=normalized(live[name]):
                    raise ValueError(f'Plan declaration mismatch for {name}')
            else:
                live[name]=body
                suffix.append(private(body))
    return style(work)+source+'\n'+'\n'.join(suffix)
