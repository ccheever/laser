"""Run the end-to-end game from the guide on the same native Cargo overlay."""
import json,os,re,subprocess
from pathlib import Path

def exercise(work):
    package='exact-game-guide'
    stage=Path(os.environ.get('GN_STAGE',work/'overlay')).resolve()
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    trace=work/package
    trace.mkdir()
    log=target/(package+'.log')
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package]
    print('testing',package,flush=True)
    with log.open('w') as stream:
        run=subprocess.run(cmd,cwd=stage/'game',env=dict(os.environ,GN_TRACE=str(trace)),
                           stdout=stream,stderr=subprocess.STDOUT)
    report=log.read_text().replace(str(stage),'$OVERLAY').replace(str(work),'$WORK').replace(str(target),'$CARGO_TARGET_DIR')
    log.write_text(report)
    totals=re.findall(r'test result: .*? (\d+) passed; (\d+) failed; (\d+) ignored;',report)
    stats={k:sum(map(int,nums)) for k,nums in zip(['passed','failed','ignored'],zip(*totals))}
    stats['entries']=sorted(p.name for p in trace.iterdir())
    stats['exit']=run.returncode
    if run.returncode or not stats.get('passed'):stats['output']=report[-4000:]
    print(package,stats,flush=True)
    (target/'native-guide.json').write_text(json.dumps(dict(command=' '.join(cmd),stats=stats))+'\n')
    return trace
