from pathlib import Path
import shutil

def inject(src):
    dataset=(src/'dataset.rs').read_text()
    predicate=dataset[dataset.index('match i.op {',dataset.index('fn dataset_reads_runtime')):dataset.index('})\n}',dataset.index('fn dataset_reads_runtime'))+1]
    module=Path('oracle/harvest.rs').read_text()
    module+='\nfn runtime_op(i:&exact_plan::bytecode::Instruction)->bool { '+predicate+' }\n'
    (src/'web_harvest.rs').write_text(module+Path('oracle/facts.rs').read_text())
    shutil.copyfile('oracle/read.rs',src/'read_harvest.rs')
    with (src/'dataset.rs').open('a') as f:
        f.write('\n'+Path('oracle/dataset.rs').read_text())
    with (src/'expr.rs').open('a') as f:
        for name,mod in [('read','read'),('web','web')]:
            f.write(f'\n#[cfg(test)] #[path="{name}_harvest.rs"] mod {mod}_harvest;\n')

def generate(src):
    shutil.copyfile("../shared/adapter/plan_view.rs",src/"shared_plan_view.rs")
    with (src/'web_harvest.rs').open('a') as f:
        f.write('\n'+Path('oracle/generated.rs').read_text())
        f.write(Path("oracle/probes.rs").read_text())
    with (src/'dataset.rs').open('a') as f:
        f.write(Path('oracle/paint_generated.rs').read_text())
        f.write('\n#[cfg(test)] pub(super) fn oracle_status(plan:&Plan,c:Code)->bool {status_text(plan,c)}\n')
