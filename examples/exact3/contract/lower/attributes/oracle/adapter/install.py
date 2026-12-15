from pathlib import Path
import shutil
here=Path(__file__).resolve().parent
def project(lower):
    stream=(here.parents[2]/'tags/oracle/adapter/attrs.rs').read_text().split('    pub fn fixed(')[0]+'}\n'
    (lower/'attribute_projection.rs').write_text((here/'projection.rs').read_text()+'\nmod stream {\n'+stream+'}\n')
    with (lower/'lib.rs').open('a') as f: f.write('\nmod attribute_projection;\n')

def install(lower):
    project(lower)
    shutil.copy(here/'scroll_bounds.rs',lower/'scroll_bounds.rs')
    shutil.copy(here/'tables.rs',lower/'tables.rs')
    attrs=lower/'attrs.rs'
    code=attrs.read_text()
    attrs.write_text(code[:code.index('pub(super) fn check_owner_clearance')]+(here/'attrs.rs').read_text())
    handlers=lower/'handlers.rs'
    code=handlers.read_text()
    handlers.write_text(code[:code.index('pub(crate) fn unheard_toggle')]+(here/'toggle.rs').read_text()+code[code.index('impl Lowerer'):])
    with (lower/'attribute_projection.rs').open('a') as f:
        f.write((here/'checks.rs').read_text())
