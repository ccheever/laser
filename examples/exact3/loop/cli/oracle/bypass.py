import re,json,shutil,subprocess
from pathlib import Path

def controls(folder,run):
    rows=json.loads(Path('oracle/responses.json').read_text())[0]
    docs,drift,_=json.loads(Path('oracle/measurements.json').read_text())
    errors={tuple(args):out.get('Err') for args,out,_ in json.loads(Path('oracle/args.json').read_text())[0]}
    expected={
        'project':'4,3,1,0,137438953473',
        'pending':'x=1\nmeasured_ms = 9\nbudget_ms = 100\n',
        'batch':'{"check":false,"failures":[],"measurements":[],"passed":true}',
        'selections':rows[4],
        'paths':'/cwdcachemain',
        'queue':"a b used 7 ms processor time (declared 2 ms). Run scripts/gate measure 'a b'\n",
        'rank':'1,10,2,1' ,'step':'17,2','part':'11','reading':'1','millis':'125',
        'finish':str((3<<32)|1),'sort':'true,1,0','reason':errors['queue','check'],
        'problem':json.loads(Path('oracle/traces.json').read_text())[1][0][-1],
        'empty':'hourly: no daily commands are due here','failure':rows[5],
        'record':'failed qualification record: log','drift':drift[0][5],'document':docs[1][-1],
        'cost':'  a: 13 ms, of which prerequisite steps 3 ms; estimated waiting 10 ms',
        'landing':'landed: 250 ms, 2 units run, 3 units reused, 1 budget misses (gate and integration 125 ms, push 125 ms)',
        'miss':"a b used 7 ms processor time (declared 2 ms). Run scripts/gate measure 'a b'",
        'measurement':rows[1],'selection':rows[2],'report':rows[4],
    }
    entries=sorted({n for p in Path('oracle/adapter').glob('*.rs')
                    for n in re.findall(r'k::lo_cli_(\w+)\(',p.read_text())})
    # Keep direct controls for operations now invoked internally in K.
    assert set(expected)-set(entries)=={'millis','landing','cost','miss','document','measurement','sort','selection','report'}
    assert set(entries)<=set(expected)
    direct=entries
    entries=sorted(expected)
    # Change only the disposable generated binding. No hooks in the port.
    abi=(folder/'abi/cli.rs').read_text()
    def inject(m):
        name=m[1]
        # A success status is zero. Discard the published lengths and data too.
        clear={'lo_cli_batch':'book.fill(0); data.fill(0); dst.fill(0);',
               'lo_cli_pending':'index.fill(0); pending.fill(0);'}.get(name,'')
        return ('    if matches!(std::env::args().nth(2).unwrap().as_str(),"default"|"reference") {return Ok(Default::default());}\n'
                +m[0]+'\n    crate::observe("'+name+'");\n'
                +'    if std::env::args().nth(2).unwrap()=="discard" {'+clear+'return Ok(Default::default());}')
    src,n=re.subn(r'    let st = unsafe \{ laser_(lo_cli_\w+)\(.*?\) \};',inject,abi)
    assert n>=len(entries)
    (folder/'observed.rs').write_text(src)
    shutil.copy('oracle/contract.rs',folder)
    cmd=['rustc','--edition=2021','-O','contract.rs','-L','.','-lstatic=cli']
    run(cmd,folder)
    counts={'call':0,'default':0,'reference':0,'discard':0}
    for name in entries:
        for mode in counts:
            r=subprocess.run(['./contract','lo_cli_'+name,mode,expected[name],rows[2]],
                             cwd=folder,stderr=subprocess.PIPE,text=True)
            if mode=='call': assert r.returncode==0,(name,r.stderr)
            else: assert r.returncode and {'reference':'no K call','default':'response differs','discard':'discarded K response'}[mode] in r.stderr,(name,r.stderr)
            counts[mode]+=1
    return dict(command=' '.join(cmd)+' && ./contract ENTRY MODE EXPECTED ROW',entries=entries,adapter=direct,counts=counts)
