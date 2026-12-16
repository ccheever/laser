"""One isolated behavioral change per public origin entry in addition to kmutate."""
from pathlib import Path
import hashlib, json, os, re, subprocess

changes={
    'transport':('and not account','and account'),
    'record':('var prev: u32=5','var prev: u32=4'),
    'unsupported':('mask=mask|1024','mask=mask|512'),
    'lacking':('b", "','b"; "'),
    'at_selected':('stage<5','stage<4'),
    'select_in':('manifest==3: return 4','manifest==3: return 5'),
    'account_message':('declares','requires'),
    'range':('status!=1','status==1'),
    'compile':('if session: return 2','if session: return 1'),
    'select':('if drawers: return 5','if drawers: return 0'),
    'at_admit_ios_collection':('qualify or account','qualify and account'),
    'publish':('kind>2','kind>3'),
    'view_prefix':('exact_account_view_','exact_origin_view_'),
    'message':('served collection','origin collection'),
    'entitle':('if not parent','if parent'),
    'entitlement':('Keychain.entitlements.der','Keychain.entitlements.xml'),
    'auth_link':('-framework','-library'),
    'link':('account and simulator','account and not simulator'),
    'start_arg':('_exact_account_origin_begin','_exact_apple_origin_start'),
    'build':('reference or development','reference and development'),
    'product_archive':('b"inputs"','b"input"'),
    'product_error':('release host','debug host'),
    'directory':('b"-projected"','b"-flat"'),
    'suffix':('b"-img"','b"-images"'),
    'command':('startup-probe','startup_probe'),
    'at_build_target_origin_archive':('stage==6','stage==5'),
    'appkit':('import AppKit','import UIKit'),
    'startup':('Origin.h','Clock.h'),
    'assets':('origin.plan','product.plan'),
}

def verify(root,work,env,pin,collect=False):
    source=(work/'allwasm.lsrk').read_text()
    count=source.count('pub fn test_origin_')
    path=root/'faults.json'
    command=['build','targeted.lsrk','--release','--lean','--target=wasm32','-o','targeted.wasm']
    run=['node','wasm.js','targeted.wasm',str(count)]
    header=dict(pin=pin,build='laser '+' '.join(command),run=' '.join(run),
        identity=hashlib.sha256(source.encode()+Path(__file__).read_bytes()+(work/'wasm.js').read_bytes()).hexdigest())
    expected={name if name.startswith('at_') else 'at_origin_'+name:change for name,change in changes.items()}
    public=set(re.findall(r'^pub fn (at_\w+)\(',source,re.M))
    assert set(expected)==public,public.symmetric_difference(expected)
    if collect:
        data=json.loads(path.read_text())
        assert all(data[key]==value for key,value in header.items())
        assert set(data['refused'])==public and all(data['refused'].values())
        return data
    refused={}
    for name,(before,after) in expected.items():
        start=source.index('pub fn '+name+'(')
        end=source.find('\n\n',start)
        assert before in source[start:end],name
        mutant=source[:start]+source[start:].replace(before,after,1)
        (work/'targeted.lsrk').write_text(mutant)
        subprocess.run([env['LASER'],*command],env=env,cwd=work,check=True,stdout=subprocess.DEVNULL)
        p=subprocess.run(run,cwd=work,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=120)
        case=re.search(r'Error: laser_(test_origin_\w+)',p.stdout)
        assert p.returncode and case,(name,p.stdout[-800:])
        refused[name]=dict(before=before,after=after,test=case[1])
        print(name,case[1],flush=True)
    data=dict(**header,refused=refused)
    path.write_text(json.dumps(data,indent=2)+'\n')
    return data

if __name__=='__main__':
    env=dict(os.environ)
    version=subprocess.check_output([env['LASER'],'--version'],text=True)
    verify(Path.cwd(),Path(env['ORIGIN_WORK']),env,re.search(r'git=(\w+)',version)[1])
