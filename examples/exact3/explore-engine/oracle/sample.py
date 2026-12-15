"""Replay committed vectors against a kmutate working copy."""
from pathlib import Path
import results, join, mutate, os, subprocess, sys

tests = {
    'prepared': ['audit_config','audit_utf8','audit_toml','audit_restore','audit_error','decode_', 'exact_fit', 'policy_', 'document','cannot','config_'],
    'data': ['source_','catalogue_'],
    'bfs': ['bfs_0_1','bfs_1_1','bfs_7_1','bfs_5_2','frontier'],
    'host': ['audit_activity','audit_timer','delivery_order','directory','action_', 'reply_', 'slots_', 'bad_text', 'arm'],
    'fixture': ['audit_scalars','measure_bits','mount', 'controls_', 'controller','names'],
    'subject': ['audit_key','audit_end','pending','bindings','queue','gate_','loans','dispatch','publication','bad_text'],
    'check': ['audit_wrap','report_', 'expect_', 'retention','controller'],
}
if sys.argv[1]=='run':
    out=Path(os.environ['CARGO_TARGET_DIR'])/'ee_sessions'
    out.mkdir(parents=True,exist_ok=True)
    status=0
    for name in sys.argv[2:] or tests:
        print(name,flush=True)
        cmd='python3 oracle/sample.py '+name
        result=subprocess.run(['kmutate',name+'.lsrk','--root','.', '--run',cmd,
            '--jobs','1','--max','8','--seed','1','--out',out/(name+'.tsv')])
        print('exit', result.returncode,flush=True)
        if result.returncode not in (0,1):
            status=1
        try:
            results.classify(out/(name+'.tsv'),Path(name+'.lsrk'))
        except (AssertionError,FileNotFoundError) as error:
            print('Unresolved sample',str(error)[:180],flush=True)
            status=1
    sys.exit(status)
else:
    path=Path('selected.lsrk')
    assert os.environ['KMUTATE_ROOT']
    path.write_text(mutate.select(join.source(),join.cases(),tests[sys.argv[1]]))
    sys.exit(subprocess.call([os.environ['LASER'],'test',path,'--json']))
