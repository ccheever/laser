"""Exercise every installed adapter entry against its original Rust result."""
from pathlib import Path
import re,shutil,subprocess
from adapter.install import entries,install,link
from tree import stage,work,overlay

here=Path(__file__).resolve().parent

def inventory():
    # Include both variants of each flag and the hand-written bridge
    # paths. Cross-check the result against the independent wire ledger.
    ops={0:'accessory',86:'symbol'}
    for (module,name),(expr,*_) in entries.items():
        if name=='rows':
            ids=[2,3]
        else:
            base=int(expr.split('+')[0])
            ids=range(base,base+(1<<expr.count('as u32')))
        for op in ids:
            assert op not in ops,(op,module,name)
            ops[op]=f'{module}::{name}'
    for op in range(78,86):
        assert op not in ops
        ops[op]='row' if op<82 else 'sections'
    replay={int(line.split(' ',1)[0]) for f in ('cases.tsv','plans.tsv')
            for line in (here/f).read_text().splitlines()}
    assert set(ops)==replay|{0},(replay-set(ops),set(ops)-replay)
    return dict(sorted(ops.items()))

def side_by_side(src,ops):
    # Keep Rust's original implementations private to the test binary.
    # The two copies share syntax types and receive the same fixture.
    ref=src/'groups_reference'
    ref.mkdir()
    modules=['cells','row_look','disabled_look','grouped']
    for module in modules:shutil.copyfile(src/(module+'.rs'),ref/(module+'.rs'))
    shutil.copytree(src/'grouped',ref/'grouped')
    (ref/'mod.rs').write_text(''.join(f'pub(crate) mod {m};\n' for m in modules))
    g=ref/'grouped.rs'
    # Avoid a duplicate inherent method and keep original row() on
    # original yielded(). No reference call goes through the test hook.
    g.write_text(g.read_text().replace('fn class_with_sides(', 'fn reference_class_with_sides(')
                 .replace('crate::row_look::','crate::groups_reference::row_look::'))
    install(src)
    link(work,overlay,challenge=True)
    # Exercise the installed method on a real Lowerer. Reuse the pinned
    # crate's empty compilation setup with no declared functions.
    path=src/'asserts.rs'
    source=path.read_text()
    start=source.index('    let mut l = Lowerer {')
    end=source.index('\n    };',start)+7
    init=source[start:end].replace('&checked.types','&types')
    with path.open('a') as f:
        f.write('''
#[cfg(test)]
pub(crate) fn probe_sides(class:&[contract_syntax::Attr],span:Span,reference:bool)
    ->Result<Vec<contract_syntax::Attr>,LowerError>{
    let file=&contract_syntax::File::default();
    let types=contract_types::Types::default();
    let ex=&contract_syntax::Expanded::default();
    let root=&ex.root;
    let shared:Vec<contract_syntax::Expr>=vec![];
'''+init+'''
    if reference{l.reference_class_with_sides(&[],class,span)}
    else{l.class_with_sides(&[],class,span)}
}
''')
    fixtures=(here/'cases.rs').read_text()
    helpers=fixtures.split('#[test]')[0]
    helpers+=fixtures[fixtures.index('fn icon('):fixtures.index('#[test]',fixtures.index('fn icon('))]
    witness=helpers+(here/'adapter/witness.rs').read_text()
    for folder in (src,ref):
        text=witness.replace('REFERENCE','true' if folder==ref else 'false')
        if folder==ref:text=text.replace('use crate::{cells,','use crate::groups_reference::{cells,')
        (folder/'grouped/witness.rs').write_text(text)
        with (folder/'grouped.rs').open('a') as f:f.write('\n#[cfg(test)] pub(crate) mod witness;\n')
    with (src/'lib.rs').open('a') as f:
        f.write('\n#[cfg(test)] mod groups_reference;\n#[cfg(test)] mod entry_checks;\n')
    tests=(here/'adapter/entry_checks.rs').read_text()
    for op in ops:
        # Compile a separate const specialization per entry and fault.
        tests+=f'\n#[test] fn uses_{op}(){{check::<{op},false>()}}\n'
        tests+=f'#[test] #[ignore] fn discards_{op}(){{check::<{op},true>()}}\n'
    (src/'entry_checks.rs').write_text(tests)

def check(run=None):
    ops=inventory()
    side_by_side(stage(),ops)
    if run is None:
        def run(label,*args,cwd,fail):
            proc=subprocess.run(args,cwd=cwd,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            (work/(label+'.log')).write_text(proc.stdout)
            assert bool(proc.returncode)==fail,proc.stdout[-1200:]
            return proc.stdout
    for fault in [False,True]:
        label,case,outcome=('entry_fallbacks','discards','FAILED') if fault else ('entry_checks','uses','ok')
        args=['cargo','test','--offline','--locked','-p','contract-lower','--lib',
              'entry_checks::'+case+'_','--','--test-threads=1']
        if fault:args.append('--ignored')
        out=run(label,*args,cwd=overlay,fail=fault)
        seen=sorted(map(int,re.findall(rf'test entry_checks::{case}_(\d+) \.\.\. {outcome}',out)))
        assert seen==list(ops),(label,set(ops)-set(seen))
        if fault:
            refused=sorted(map(int,re.findall(r'^discarded installed K answer (\d+)$',out,re.M)))
            assert refused==seen,(label,set(seen)-set(refused))
        print(label,len(seen),flush=True)
    return dict(entries=len(ops),refused=len(refused),operations=ops,discarded=refused)

if __name__=='__main__':check()
