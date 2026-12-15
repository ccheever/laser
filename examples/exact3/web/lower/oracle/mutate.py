"""Run each mutant against the corresponding slice of the committed replay."""
from pathlib import Path
import os, subprocess, shutil, sys
from replay import replay_vectors
from stage import stage_k

def sweep(work, target):
    folder=work/('mut_'+target)
    folder.mkdir(exist_ok=True)
    src=target+'.lsrk'
    paths=Path('order').read_text().splitlines()
    relevant={
        'expr_helpers': (['source','map','defs','concat','masks'],['expr_calls.lsrk','vendor/plan/code/bytecode.lsrk']),
        'expr_calls': (['map'],['expr_helpers.lsrk','vendor/plan/code/bytecode.lsrk']),
        'expr_analysis': (['reuse'],[]),
        'expr_alternatives': (['lift','evidence'],[]),
        'witness': (['sha','bytes','digest'],['vendor/base/006/digest.lsrk']),
    }
    labels,deps=relevant[target]
    staged=stage_k(folder,deps+[src]).read_text()
    body=Path(src).read_text()
    imports='\n'.join(line for line in body.splitlines() if line.startswith('from '))
    impl='\n'.join(line for line in body.expandtabs(2).splitlines() if not line.startswith('from '))
    assert impl in staged
    (folder/'head').write_text(staged.split(impl)[0])
    shutil.copy(src,folder)
    tests=replay_vectors()+'\n'+Path('oracle/private.lsrk').read_text()
    prefix='pub fn test_web_lower_'
    selected=[prefix+x for x in tests.split(prefix)[1:] if any(x.startswith(label) for label in labels)]
    assert selected
    (folder/'tail').write_text('\n'+'\n'.join(selected).expandtabs(2))
    command=f'''(cat head; sed '/^from /d' {src} | expand -t2; cat tail) > trial.lsrk && "$LASER" test trial.lsrk --json'''
    result=Path('oracle')/(target+'_mutations.tsv')
    subprocess.run(['kmutate',str(folder/src),'--root',str(folder),'--run',command,'--out',str(result)],check=True)

if __name__=='__main__':
    for target in sys.argv[1:]:
        sweep(Path(os.environ['TMPDIR']),target)
