"""Run the same supplementary fixtures with the linked K, after the stock suites."""
from pathlib import Path
import os,json,shutil,subprocess,re
work=Path.cwd()
dst=work/'integrated'
src=dst/'contract/lower/src'
ref=work/'reference/contract/lower/src'
for name in 'vectors schema_cases typed trees commands tx_tree module_inputs attr_inputs inputs lowerer'.split():
    shutil.copyfile(ref/(name+'.rs'),src/(name+'.rs'))
if 'mod vectors;' not in (src/'lib.rs').read_text():
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod vectors;\n')
orig_src=Path(os.environ['RUST_TREE'])/'contract/lower/src'
native=(orig_src/'native.rs').read_text()
typed=(orig_src/'native_typed.rs').read_text()
original='mod reference {\nuse crate::{tags,err,LowerError};\nuse super::*;\n'
original+='use crate::tags::Tag; use exact_kernel_style::{NodeType, StyleId};\n'
original+='use contract_syntax::File;\n'
original+=native[native.index('pub(crate) fn name_the_fix'):native.index('/// The props besides')]
original+=native[native.index('pub fn module_tags('):native.index("impl Lowerer")]
original+=native[native.index('pub fn names_tokens_outside_views'):native.index('/// A view command')]
original+=native[native.index('const RESERVED'):native.index('/// Whether an attribute')]
original+=native[native.index('pub(crate) fn declared('):native.index('/// `attrs`, written')]
swipe=(orig_src/'swipe_rows.rs').read_text()
original+='pub(super) '+swipe[swipe.index('fn untyped('):swipe.index('fn implied(')]
for file,target in [('a11y_merge','a11y'),('chrome','chrome'),('swipe_rows','swipe')]:
    shutil.copyfile(orig_src/(file+'.rs'),src/('reference_'+target+'.rs'))
oracle=Path(__file__).resolve().parents[1]
hosts=re.search(r'CL_TX_HOST: Slice\[u8\]=b"([^"]+)"',(oracle.parent/'native.lsrk').read_text())[1]
(src/'hosts.rs').write_text(json.dumps(hosts.split()))
adapter=Path(__file__).with_name('swipe_rows.rs').read_text()
(src/'swipe_rows.rs').write_text(adapter+'\n#[cfg(test)] pub(crate) fn test_erase(e: &mut Expr, keep: bool) { untyped(e, keep) }\n')
original+=native[native.index('pub(crate) fn check_command'):native.index('#[cfg(test)]')]
original+=typed[typed.index('pub(crate) fn names_case'):typed.index('impl Lowerer')]
(src/'stress.rs').write_text(original+'}\n'+(oracle/'stress.rs').read_text()+'\n'+(oracle/'generated_trees.rs').read_text())
if 'mod stress;' not in (src/'lib.rs').read_text():
    with (src/'lib.rs').open('a') as f: f.write('\n#[cfg(test)] mod stress;\n')
trace=work/'extra.trace'
trace.unlink(missing_ok=True)
env=dict(os.environ,TRANSFORMS_LIB=str(work),TRANSFORMS_TRACE=str(trace),
         TRANSFORM_TREES=str(work/'trees'),TRANSFORM_STRESS=str(work/'samples'),TRANSFORM_VECTORS=str(work/'integrated.tsv'),TRANSFORM_DETAILS=str(work/'integrated-trees.txt'))
cmd=['cargo','test','--offline','--locked','-p','contract-lower','--lib','--','vectors::harvest_transforms','stress::generated_transforms','stress::generated_trees','stress::direct_transforms','stress::adapter_boundaries']
for path in ('trees','samples','integrated.tsv','integrated-trees.txt'):
    (work/path).unlink(missing_ok=True)
run=subprocess.run(cmd,cwd=dst,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(run.stdout,flush=True)
run.check_returncode()
summary=re.search(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',run.stdout)
passed,failed,ignored=map(int,summary.groups())
assert passed==len(cmd[cmd.index('--')+1:]) and not failed and not ignored
entries = ['cl_is_module_tag','cl_native_typed_fits','cl_native_typed_receives',
           'cl_native_typed_names_case','cl_native_prop_step','cl_native_check_command',
           'cl_chrome_vertical','cl_chrome_loop','cl_chrome_route_arm']
trees = {}
for line in (work/'trees').read_text().splitlines():
    name,count,errors=line.split()
    trees[name]=dict(inputs=int(count),with_diagnostics=int(errors))
assert set(trees)=={'chrome','swipe_rows','a11y_merge'}
results=dict(passed=passed,failed=failed,ignored=ignored,
             generated=dict(iterations=int((work/'samples').read_text()),entries=entries,trees=trees),
             command=' '.join(cmd),reached=sorted(set(trace.read_text().splitlines())))
assert {'cl_native_tag','cl_native_declared','cl_a11y_merge_mark_merged_view','cl_swipe_rows_erase'} <= set(results['reached'])
for orig,actual in [('vectors.tsv','integrated.tsv'),('reference-trees.txt','integrated-trees.txt')]:
    a=(work/orig).read_text().splitlines()
    b=(work/actual).read_text().splitlines()
    assert len(a)==len(b)
    errors=[i+1 for i,(x,y) in enumerate(zip(a,b)) if x!=y]
    assert not errors,(actual,errors)
    results[actual]=len(a)
from bypass import check_bypasses
probes=[s for s in cmd[cmd.index('--')+1:] if not s.startswith('stress::generated_')]
results['bypass']=check_bypasses(work,dst,env,probes,results['reached'])
(work/'extra.json').write_text(json.dumps(results))
print(results)
