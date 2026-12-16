"""Run after differential, in the same target, before another release build."""
from pathlib import Path
import os,re,subprocess

root=Path(os.environ['RUST_TREE'])
work=Path(os.environ['CARGO_TARGET_DIR'])/('web-transaction'+os.getenv('TX_JOB',''))
source=(root/'web/src/tx_opt.rs').read_text()
body=re.search(r'(?ms)^pub\(crate\) fn has_virtualized_list\(.*?^}',source)[0]
fixture=Path('oracle/virtualized.rs').read_text().split('pub(super) fn compare')[0]
entry=Path('oracle/adapter/entries.rs').read_text().split('// tx_opt has_virtualized_list\n')[1].split('\n// ')[0]
driver=work/'plan_bench.rs'
driver.write_text('extern crate exact_plan as pinned_plan;\nmod transaction_k {include!("transaction.rs");}\n'+
    fixture+body+'\nfn adapted(plan:&Plan)->bool{\n'+entry+'}\n'+Path('oracle/plan_bench.rs').read_text())
exe=work/'plan_bench'
subprocess.run(['rustc','--edition=2021','-O','-Cpanic=abort','-Awarnings',driver,'-L',work,
                '-lstatic=transaction','@'+str(work/'link.args'),'-o',exe],check=True)
out=subprocess.check_output([exe],text=True)
Path('plan-baseline.txt').write_text(out)
print(out,end='')
