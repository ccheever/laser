import os,subprocess,sys,json
name=sys.argv[1]+'_test.lsrk'
cmd=os.environ['LASER']
subprocess.run([cmd,'build',name,'--release','--lean','--target=wasm32','-o','tests.wasm'],check=True)
n=int(subprocess.check_output(['node','wasm.js']))
assert n>0
if len(sys.argv)>2:
    r=json.loads(subprocess.check_output([cmd,'test',name,'--json','--native-timeout-ms','3600000']))
    assert r['ok'] and r['passed']==n and r['entry_errors']==0 and r['entries'][0]['status']=='complete'
    print(n)
