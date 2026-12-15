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
    tables=lower/'tables.rs'
    code=tables.read_text()
    begin=code.index('pub(crate) fn is_div')
    end=code.index('\n}',begin)+2
    tables.write_text(code[:begin]+'pub(crate) fn is_div(tag:&str)->bool {cl_ffi::cl_tables_is_div(tag.as_bytes()).unwrap()}\n'+code[end:])
