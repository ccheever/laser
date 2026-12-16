"""Replay the same freshly generated native K tests as wasm32 exports."""
import csv,hashlib,json,os,re,subprocess
from pathlib import Path
target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
laser=os.environ['LASER']
records={}
commands=[]
def run(args,cwd):
    r=subprocess.run(args,cwd=cwd,text=True,capture_output=True)
    commands.append(dict(command=' '.join(map(str,args)).replace(laser,'$LASER').replace(str(target),'$CARGO_TARGET_DIR').replace(str(Path.cwd()),'.'),exit=r.returncode))
    if r.returncode:raise SystemExit((r.stdout+r.stderr)[-1800:])
    return r.stdout

def replay(name,folder,source,expected):
    text=source.read_text()
    prepared=re.sub(r'(?m)^@export_abi\n(?=pub fn test_)','',text)
    body,count=re.subn(r'(?m)^pub fn test_', '@export_abi\npub fn test_',prepared)
    assert count==expected and count>0,(name,count,expected)
    local=folder/(name+'_portable.lsrk')
    local.write_text(body)
    out=run([laser,'build',local,'--target=wasm32','--release','--lean','-o',local.with_suffix('.wasm')],folder)
    passed=int(run(['node',Path('oracle/wasm.cjs').resolve(),local.with_suffix('.wasm')],folder))
    assert passed==count
    stats=list(map(int,re.search(r'LEAN (\d+)/(\d+)',out).groups()))
    records[name]=dict(source_sha256=hashlib.sha256(text.encode()).hexdigest(),tests=passed,lean=stats)
    print('wasm32',name,passed,flush=True)
current=json.load(open('combined-evidence.json'))
assert current['compiler']==os.environ['K_PIN'] and current['exact3']==os.environ['EXACT3_PIN']
for group in csv.DictReader(open('GROUPS.tsv'),delimiter='\t'):
    name=group['group']
    if name=='corpus':continue
    folder=target/('vulkan_'+name)
    if name=='admission':folder=target/'vulkan_admission_wide'
    expected=current['groups'][name]['tests']
    replay(name,folder,folder/'replay.lsrk',expected)
    for unit, count in current["groups"][name].get("additional_tests", {}).items():
        replay(name+"_"+unit, folder/unit, folder/unit/"replay.lsrk", count)
    if name=='workers':
        for unit,count in current['groups'][name]['session_tests'].items():
            replay('workers_'+unit,folder,folder/(unit+'.lsrk'),count)
    if name=='access':
        replay('access_leases',folder/'leases',folder/'leases/test.lsrk',current['groups'][name]['leases'])
folder=target/'vulkan_join'
replay('schema',folder,folder/'consumer.lsrk',json.load(open('combined-evidence.json'))['joined']['schema']['records'])
data=dict(compiler=os.environ['K_PIN'],exact3=os.environ['EXACT3_PIN'],modules=records,commands=commands)
Path('wasm-evidence.json').write_text(json.dumps(data,indent=2)+'\n')
