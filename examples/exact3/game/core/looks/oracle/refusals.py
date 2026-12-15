"""Compare refusal text and the observable state retained after a panic."""
from pathlib import Path
import os, subprocess

def check(game, work, rlib, deps):
    here=Path(__file__).parent
    src=game/'core/src'
    publish=(src/'publish.rs').read_text()
    names=publish[publish.index('/// Publication names to their places'):publish.index('#[cfg(not(debug_assertions))]\nimpl Names')]
    restarts=(src/'restarts.rs').read_text()
    answers=[]
    for adapter in (False,True):
        path=work/('adapted' if adapter else 'original')
        path.mkdir()
        (path/'refusals.rs').write_bytes((here/'refusals.rs').read_bytes())
        if adapter:
            (path/'log.rs').write_bytes((here/'adapter/log.rs').read_bytes())
            names=(here/'adapter/names.rs').read_text()
            restarts=restarts[:restarts.index('trait Observed')]+(here/'adapter/restarts.rs').read_text()
        else:
            (path/'publish').mkdir()
            (path/'publish/name_work.rs').symlink_to(src/'publish/name_work.rs')
            names='mod name_work;\n'+names
        (path/'publish.rs').write_text(names+'\n#[derive(Default)] pub struct Rows {pub names:Names}\n')
        (path/'observer.rs').write_text(restarts)
        options=['--cfg','adapter','-Lnative='+str(work),'-lstatic=looks'] if adapter else []
        subprocess.run(['rustc','--edition=2021','-Coverflow-checks=yes',path/'refusals.rs',
            '--extern',f'exact_game_core={rlib}',*deps,*options,'-o',path/'refusals'],
            cwd=game,env=dict(os.environ,LOOKS_ABI=str(work/'abi/looks.rs')),check=True)
        answers.append(subprocess.check_output([path/'refusals'],text=True))
    assert answers[0]==answers[1] and answers[0],answers
    print(answers[0],flush=True)
    return answers[0].splitlines()
