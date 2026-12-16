from pathlib import Path as P
import shutil
def stage_vendor(d):
    for f in P("vendor/base").glob("*.lsrk"):shutil.copy(f,d)
    text=P("vendor/style/scale.lsrk").read_text()
    for record in ('base_Decimal','base_Width','base_compare','base_scalar','base_validate'):
        text=text.replace(record,'KsView_'+record)
    (d/'scale.lsrk').write_text(text)
