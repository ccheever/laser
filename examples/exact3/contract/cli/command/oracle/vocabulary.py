"""Drive the landed vocabulary implementation with the exact command tail."""
from group_runner import repo,work,run,laser,oracle,rustc,target,rust,evidence
import shutil


def vocabulary():
    root=repo.parent/'vocabulary'
    dest=work/'vocabulary'
    dest.mkdir(exist_ok=True)
    run(1,'stage_vocabulary',['python3',root/'oracle/prepare.py'],cwd=root,CARGO_TARGET_DIR=work)
    run(1,'link_vocabulary',[laser,'build','tryout.lsrk','--symbol-prefix','cmd_vocab_',
                           '--release','--lean','--static-lib','libtryout.a','--emit-abi','abi'],cwd=dest)
    shutil.copy(oracle/'vocabulary.rs',work)
    rustc('vocabulary','vocab_check','-Lnative=.','-Lnative=vocabulary','-lstatic=dispatch','-lstatic=tryout')
    rows=run(2,'vocabulary_output',['./vocab_check',target/'release/contract'],EXACT_ROOT=rust)
    assert rows.count('matched ')==5
    evidence['rungs']['2'][-1]['cases']=rows.count('matched ')
