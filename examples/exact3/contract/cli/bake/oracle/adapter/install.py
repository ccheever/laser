"""Install only in the throwaway copy made by the lead's stock helper."""
from pathlib import Path
import os, shutil
work=Path.cwd()
tree=work/'tree'
assert (tree/'.cli-scratch-copy').exists()
src=tree/'contract/cli/src'
original=Path(os.environ['RUST_TREE'])/'contract/cli/src'
here=Path(__file__).resolve().parent
shutil.copyfile(here/'plan.rs',src/'bake_loan.rs')
(src/'lib.rs').write_text((original/'lib.rs').read_text()+'\nmod bake_loan;\n')
for name in ['activities','midi']:
    (src/(name+'.rs')).write_text((here/'shape.rs').read_text().replace('MODULE',name))
shutil.copyfile(here/'deps.rs',src/'bake_deps.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod bake_deps;\n')

def replace(path,start,end,new):
    s=(original/path).read_text()
    i=s.index(start)
    j=s.index(end,i) if end else len(s)
    (src/path).write_text(s[:i]+new+s[j:])

replace('bake/facts.rs','pub(super) fn resources_reading_clock',None,'''
pub(super) fn resources_reading_clock(plan: &Plan, flags: &[bool]) -> Vec<bool> {
    let mut dst=vec![0;plan.resources.len()];
    let n=cli_k::cli_resources_reading_clock(&crate::bake_deps::pack(plan,flags), &mut dst).unwrap();
    assert_eq!(n,dst.len() as i64);
    dst.into_iter().map(|x|x!=0).collect()
}
''')
replace('bake/mod.rs','fn resource_reads_store_dep(', '#[cfg(test)]\nmod tests', '''
fn resource_reads_store_dep(plan: &Plan, index: usize, flags: &[bool]) -> bool {
    let mut dst=vec![0;plan.resources.len()];
    let n=cli_k::cli_bake_reads_store(&crate::bake_deps::pack(plan,flags), &mut dst).unwrap();
    assert_eq!(n,dst.len() as i64);
    dst[index]!=0
}

fn resource_deps_ready(plan: &Plan, row: &exact_plan::ResourcesRow, flags: &[bool]) -> bool {
    let index=plan.resources.iter().position(|r|std::ptr::eq(r,row)).unwrap();
    let mut dst=vec![0;plan.resources.len()];
    let n=cli_k::cli_bake_deps_ready(&crate::bake_deps::pack(plan,flags), &mut dst).unwrap();
    assert_eq!(n,dst.len() as i64);
    dst[index]!=0
}
''')
shutil.copyfile(here/'facts.rs',src/'bake_host.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod bake_host;\n')
facts=src/'bake/facts.rs'
clock=facts.read_text().split('pub(super) fn resources_reading_clock')[1]
facts.write_text((here/'answers.rs').read_text()+'\npub(super) fn resources_reading_clock'+clock)
shutil.copyfile(here/'lint_loan.rs',src/'lint_loan.rs')
shutil.copyfile(here/'lint.rs',src/'bake_lint.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod lint_loan;\n')
shutil.copyfile(here/'tree_loan.rs',src/'tree_loan.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod tree_loan;\n')
replace('bake/tree.rs','    pub(super) fn new(', '    fn alloc(', (here/'tree.rs').read_text())
shutil.copyfile(here/'measure_loan.rs',src/'measure_loan.rs')
with (src/'lib.rs').open('a') as f:
    f.write('mod measure_loan;\n')
replace('bake/layout.rs','        let size = [', 'fn lower_dim(', (here/'measure.rs').read_text())
