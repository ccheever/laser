from pathlib import Path
from join import library,joined,import_records
def assemble(src,lead):
    files=[lead/'tags'/name for name in ('tables.lsrk','lookup.lsrk','valued.lsrk','validation.lsrk')]
    files.extend(lead/'vendor'/(p+'.lsrk') for p in ['plan/types','plan/semantics/sources','base/table','base/libm/remainder'])
    files.extend(lead/'styles'/(p+'.lsrk') for p in ['fold_budget','fold_math','fold_values','fold_scope','fold','shorthands','branches','computed','fold_link','sides','template'])
    files.append(lead/'assets/roles.lsrk')
    files.extend(src/p for p in (src/'sources.txt').read_text().splitlines())
    return import_records(library(syntax=True)+'\n'+'\n'.join(joined(f).expandtabs(2) for f in files))
