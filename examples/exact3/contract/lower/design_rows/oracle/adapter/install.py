from pathlib import Path
import shutil
here=Path(__file__).parent
def install(lower,bindings="cl_ffi"):
    path=lower/'theme/inherit.rs'
    original=path.read_text()
    path.write_text((here/'inherit.rs').read_text()+'\n'+original[original.index('#[cfg(test)]\nmod tests'):])
    shutil.copyfile(here/'control_roles.rs',lower/'control_roles.rs')
    shutil.copyfile(here/'view.rs',lower/'dr_view.rs')
    with (lower/'lib.rs').open('a') as f:
        f.write('\nmod dr_view;\n')
        f.write(f'extern crate {bindings} as dr_ffi;\n')
    path=lower/'theme/rows.rs'
    raw=path.read_text()
    # Copy declarations, imports and the unchanged test module only.
    def keep(start,end):
        return raw[raw.index(start):raw.index(end,raw.index(start))]
    decls='\n'.join([keep('//! The design server','impl Left {'),
        keep('/// A literal row,','impl Typing {'),
        keep('/// What lowering judges','impl Declared {'),
        keep('/// Where a literal is written','impl Place {'),
        keep('/// A row the retention build','/// Each of `rows`')])
    assert 'fn ' not in decls
    path.write_text(decls+'\n'+(here/'tape.rs').read_text()+'\n'+(here/'retention.rs').read_text()+'\n'+(here/'query.rs').read_text()+'\n'+raw[raw.index('#[cfg(test)]\nmod tests'):])
