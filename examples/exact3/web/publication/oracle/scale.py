from pathlib import Path
import os,subprocess,json,file_compare,handoff
work=Path(os.environ['TMPDIR'])
src=Path(os.environ['RUST_TREE'])/'web/src'
for name,file in [('PRIVATE_POLICY','policy.rs'),('BINDINGS','publication.rs'),('PRIVATE_HISTORY','history.rs'),('PRIVATE_BUNDLE','bundle.rs'),('PRIVATE_TAG','tag.rs')]:
    os.environ[name]=str(work/file)
os.environ['HAPTIC_JS']=str(src/'press-haptic.js')
p=work/'scale.rs'
prefix=Path('oracle/modules.rs').read_text().split('fn main()')[0]
source=(src/'route_window.rs').read_text()
start=source.index('pub(crate) fn app_id_hash')
body=source[start:source.index('\n}',start)+2]
prefix=prefix.replace('struct Plan {','struct Plan { routes: Vec<Route>,')
prefix=prefix[:prefix.index('mod route_window')] + """
#[derive(Clone,Copy)]
struct Id(u32);
struct Route { name: &'static str, pattern: &'static str, parent: Option<Id> }
impl Plan { fn str(&self, s: &'static str) -> &'static str { s } }
mod route_window {
    use sha2::{Digest,Sha256};
    use super::Plan;
""" + body + "\n}\n" + prefix[prefix.index('mod press_haptic'):]
# Compare the publication expression with its exact output helpers.
o=(src/'output.rs').read_text()
constants=o[o.index('pub(crate) const COVERING_CSS'):o.index(');',o.index('pub(crate) const TABPANEL_COVERING_CSS'))+2]
def function(name):
    start=o.index('pub(crate) fn '+name+'(')
    return o[start:o.index('\n}',start)+2]
lib=(src/'lib.rs').read_text()
expr=lib[lib.index('let route_css = if page.covered'):lib.index('let editable_sheet =')]
expr=expr.replace('output::plan_has_tabpanel(&plan)','tabpanel').replace('page.covered','covered').replace('page.split_style','split')
prefix+='mod output {\n'+constants+'\n'+function('covering_css')+'\n'+function('append_scheme')+'\n}\n'
prefix+='fn sheet(root_css:&str,layout_css:&str,split:&str,fonts:&str,scheme:Option<&str>,covered:bool,tabpanel:bool)->String{\n'+expr+'root_css\n}\n'
p.write_text(prefix+Path('oracle/scale.rs').read_text())
subprocess.run(['rustc','--edition=2021','-O','-Awarnings',p,'@'+str(work/'rust.args'),'-L',work,'-lstatic=publication','-o',work/'scale'],check=True)
count,regions=map(int,subprocess.check_output([work/'scale'],text=True).split())
assert count==1000000
result=dict(region_combinations=regions,generated_modules=count,generated_route_modules=count,generated_embed_starts=count,generated_embed_usage=count,generated_summaries=count,generated_sheets=count,
            command='python3 -B oracle/scale.py',compiler_pin=os.environ['K_PIN'],
            rustc=subprocess.check_output(['rustc','--version'],text=True).strip())
result['generated_file_pipelines']=file_compare.run(work,src)
assert result['generated_file_pipelines']==1000000
result['generated_pages']=handoff.run(work,src)
result['generated_embed_requests']=result['generated_notes']=result['generated_cache_transfers']=result['generated_pages']
skips=subprocess.check_output(['python3','-B','oracle/bypass.py'],text=True)
result['bypasses_refused']=[row.split()[-1] for row in skips.splitlines() if row.startswith('skip refused ')]
result['rust_replacements_refused']=[row.split()[-1] for row in skips.splitlines() if row.startswith('replacement refused ')]
result['dispatch_comparisons']=int(next(row.split()[-1] for row in skips.splitlines() if row.startswith('dispatch comparisons ')))
assert len(result['bypasses_refused'])==34 and result['bypasses_refused']==result['rust_replacements_refused']
result['seal_mib']=700
result['reverse_pages']=65536
result['generated_warning_pairs_and_roots']=int(skips.splitlines()[-1].split()[-1])
assert result['generated_warning_pairs_and_roots']==1000000
print(result)
(work/'scale.json').write_text(json.dumps(result,indent=2)+'\n')
