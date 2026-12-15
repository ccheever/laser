"""Replace only production bodies on the isolated CLI test tree."""
from pathlib import Path
import hashlib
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
    return body[:m.start()]+body[stop:]

subprocess.run(['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O',
                'abi/loc.rs','-L','native='+str(work),'-lstatic=loc','-o','libcli_k.rlib'],check=True)
digest=hashlib.sha256((work/'libcli_k.rlib').read_bytes()).hexdigest()
body=(src/'map.rs').read_text()
body=body.replace('    #[inline(never)]\n    pub fn read_development_table','    pub fn read_development_table')
for name in ('plan_digest','contract_revision','contract_revision_label','public_path',
             'written_there','steps','caller_record_count','component_costs','source_range','encode_sites','read_development_table'):
    body=remove(body,name)
a=body.index("        // Each instance's copy")
b=body.index('        let (mut walk_steps',a)
body=body[:a]+'        let traversal = LocWalk::new(&self.sites);\n'+body[b:]
body=body.replace('self.steps(i, &copies)','traversal.steps(i)')
# Remove dangling doc comments for methods removed at the end of an impl.
body=re.sub(r'(?:^ *///.*\n)+\s*\n(?=})','',body,flags=re.M)
(dest/'map.rs').write_text(body+'\n// '+digest+'\n'+(here/'map.rs').read_text())
for name in ('style_sites.rs','component_costs.rs'):
    shutil.copyfile(here/name,dest/name)
s=(src/'selection_sites.rs').read_text()
(dest/'selection_sites.rs').write_text(s[:s.rindex('impl SourceMap {')]+(here/'selection.rs').read_text())
s=(src/'omitted_sites.rs').read_text()
s=s.replace('self.sites.nodes.iter().map(|site| site.omitted.len()).sum()', '''cli_k::cli_source_map_omitted_style_record_count(&self.sites.nodes.iter().map(|site|site.omitted.len() as u32).collect::<Vec<_>>()).unwrap() as usize''')
(dest/'omitted_sites.rs').write_text(s)
for name in ['src/map_tests.rs','tests/it/source_locations.rs','tests/it/source_map.rs']:
    assert (dest.parent/name).read_bytes()==(src.parent/name).read_bytes()
