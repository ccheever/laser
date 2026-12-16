"""Replace only production bodies on the isolated CLI test tree."""
from pathlib import Path
import hashlib
from observer import instrument, diagnostic_faults
import os
import re
import shutil
import subprocess

here=Path(__file__).resolve().parent
work=Path.cwd()
src=Path(os.environ['RUST_TREE'])/'contract/cli/src'
dest=work/'tree/contract/cli/src'
assert (work/'tree/.cli-scratch-copy').exists()
assert dest.resolve()!=src.resolve()

def remove(body, name):
    m = re.search(r'^( *)(?:pub(?:\(crate\))? )?fn '+name+r'(?:<|\()',body,re.M)
    assert m, name
    stop=body.index('\n'+m[1]+'}',m.end())+len(m[1])+2
    prefix=body[:m.start()]
    while prefix.rstrip().split('\n')[-1].lstrip().startswith('///'):
        prefix=prefix.rstrip().rsplit('\n',1)[0]+'\n'
    return prefix+body[stop:]

instrument(work)
subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                'loc_observed.rs','-L','native='+str(work),'-lstatic=loc','-o','libcli_k.rlib'],check=True)
digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
body=(src/'map.rs').read_text().replace('CaptureSites, Declared, Origin','CaptureSites, Origin').replace('use std::io::Write;','')
body=body.replace('    #[inline(never)]\n    pub fn read_development_table','    pub fn read_development_table')
body=body.replace("pub struct SourceMap {","pub struct SourceMap {\n    lease: [u32; 7],")
body=body.replace("let mut cx = crate::cx::CompileCx::empty();","let mut cx = loc_context();")
body=body.replace("    .and_then(|(lowered, map)| {","    .map_err(|errors| loc_errors(&errors, false))\n    .and_then(|(lowered, map)| {")
for name in ('new','compiled_design','publication_declarations','relocate_sources_through','source_graph','publication_graph','compile_path_mapped_inline','at','written','json','development_location','bake_error','component_locations','at_file','declarations','declarations_json','write_declarations','quote','plan_digest','contract_revision','contract_revision_label','public_path',
             'written_there','steps','caller_record_count','component_costs','source_range','encode_sites','read_development_table'):
    body=remove(body,name)
body=body.replace('entries: std::collections::BTreeMap<(u8, u64), DevelopmentLocation>,','entries: LocEntries,')
a=body.index("impl DevelopmentTable {")
body=body[:a]+body[body.index('\n}',a)+2:]
# Remove dangling doc comments for methods removed at the end of an impl.
body=re.sub(r'(?:^ *///.*\n)+\s*\n(?=})','',body,flags=re.M)
(dest/'map.rs').write_text(diagnostic_faults(body+'\n// '+digest+'\n'+''.join((here/f).read_text() for f in ['capacity.rs','map.rs','bake.rs','document.rs','table.rs','callers.rs','design.rs','leases.rs','dispatch.rs'])))
for name in ('style_sites.rs','component_costs.rs'):
    shutil.copyfile(here/name,dest/name)
s=(src/'selection_sites.rs').read_text()
s=s[:s.index("impl SourceMap {")]
s=s.replace('{AttributeArms, CaptureSites, Profile}','CaptureSites')
s=s[:s.index("use serde_json")]
(dest/'selection_sites.rs').write_text(s+(here/'selection.rs').read_text())
(dest/'omitted_sites.rs').write_text((here/'omitted.rs').read_text()+'\n'+(here/'definitions.rs').read_text())
for name in ['src/map_tests.rs','tests/it/source_locations.rs','tests/it/source_map.rs']:
    assert (dest.parent/name).read_bytes()==(src.parent/name).read_bytes()
