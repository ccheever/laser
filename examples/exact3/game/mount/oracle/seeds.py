import tempfile,os,sys,subprocess as sp
from pathlib import Path
import build,wasm,capture,harvest
def small(file):
    if file in ['channel','record','windows']:
        return ''.join(Path(f+'.lsrk').read_text() for f in ['channel','record','windows','oracle/endpoints'])
    if file=='forecast':
        from vectors import forecast
        return Path('forecast.lsrk').read_text()+''.join(forecast(Path.cwd()))
    if file=='ledger':
        return Path('ledger.lsrk').read_text()+''.join(harvest.ledger_cases(Path('oracle')))
    return build.api()+capture.drive_case(Path.cwd())+Path('oracle/branches.lsrk').read_text()
def mutations(tmp):
    result={}
    for file in ('forecast','record','windows','channel','ledger','host','mount','lifecycle','replies','step'):
        tsv=tmp/(file+'.tsv')
        command='if test -n "$LANE_ROOT"; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B oracle/seeds.py '+file
        cmd=['kmutate',file+'.lsrk','--root','.', '--max','1','--seed','1','--out',str(tsv),'--run',command]
        print(*cmd,flush=True)
        p=sp.run(cmd,stdout=sp.PIPE,stderr=sp.STDOUT,text=True)
        print(p.stdout,flush=True)
        (tmp/(file+'.log')).write_text(p.stdout)
        result[file]=p.returncode
    return result
if __name__=='__main__':
    if sys.argv[1]=='all':
        print(mutations(Path(os.environ['TMPDIR'])))
    else:
        with tempfile.TemporaryDirectory() as d:
            wasm.wasm(Path(d),small(sys.argv[1]))
