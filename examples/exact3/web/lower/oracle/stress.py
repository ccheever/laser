from pathlib import Path
import os


def native(work,rust,stage,run):
    h=(rust/'web/src/expr_helpers.rs').read_text()
    (work/'concat.rs').write_text(h[h.index('pub(crate) fn concat_fits'):])
    run('rustc','--edition=2021','-O','-Cpanic=abort','@'+str(work/'link.args'),
        'oracle/native.rs','-L',work,'-lstatic=weblower','-o',work/'native',
        env=dict(os.environ,BINDINGS=str(work/'weblower.rs'),CONCAT=str(work/'concat.rs')))
    good,bad=map(int,run(work/'native').split())
    assert good>=1000000 and bad>0
    stage['concat_generated_per_writer']=dict(valid=good,invalid=bad)
