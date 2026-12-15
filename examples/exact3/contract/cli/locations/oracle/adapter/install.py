"""Replace only production bodies on the isolated CLI test tree."""
from pathlib import Path
import hashlib
from observer import instrument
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
body=(src/'map.rs').read_text()
body=body.replace('    #[inline(never)]\n    pub fn read_development_table','    pub fn read_development_table')
for name in ('at','written','json','development_location','bake_error','component_locations','at_file','declarations','declarations_json','write_declarations','quote','plan_digest','contract_revision','contract_revision_label','public_path',
             'written_there','steps','caller_record_count','component_costs','source_range','encode_sites','read_development_table'):
    body=remove(body,name)
body=body.replace('entries: std::collections::BTreeMap<(u8, u64), DevelopmentLocation>,','entries: LocEntries,')
a=body.index("impl DevelopmentTable {")
body=body[:a]+body[body.index('\n}',a)+2:]
# Remove dangling doc comments for methods removed at the end of an impl.
body=re.sub(r'(?:^ *///.*\n)+\s*\n(?=})','',body,flags=re.M)
(dest/'map.rs').write_text(body+'\n// '+digest+'\n'+''.join((here/f).read_text() for f in ['map.rs','bake.rs','document.rs','table.rs','callers.rs']))
for name in ('style_sites.rs','component_costs.rs'):
    shutil.copyfile(here/name,dest/name)
s=(src/'selection_sites.rs').read_text()
a=s.index('        let first = Span::at')
b=s.index('        self.selection_range(',a)
s=s[:a]+'''        let end = cli_k::cli_loc_declaration_end(self.sources.texts[source].as_bytes(),line).unwrap();
        if end==-4 {return Err("missing declaration line".into())}
        if end<0 {return Err(super::loc_error(end))}
'''+s[b:].replace('text.len() as u32 + 1','end as u32',1)
a=s.index('        let lines = lines.entry(')
b=s.index('        Ok(Some(json!',a)
s=s[:a]+'''        let Some([yes,no,condition])=loc_arm(text,source,arm)? else {return Ok(None)};
'''+s[b:].replace('range(yes)?','yes').replace('range(no)?','no').replace('range(arm.condition)?','condition')
a=s.index('                        let mut links = vec![];')
b=s.index('                        sides.push(',a)
s=s[:a]+'''                        let links=loc_links(&folded,tuple,side,name,&mut range)?;
'''+s[b:]
(dest/'selection_sites.rs').write_text(s[:s.rindex('impl SourceMap {')]+(here/'selection.rs').read_text())
shutil.copyfile(here/'omitted.rs',dest/'omitted_sites.rs')
for name in ['src/map_tests.rs','tests/it/source_locations.rs','tests/it/source_map.rs']:
    assert (dest.parent/name).read_bytes()==(src.parent/name).read_bytes()
