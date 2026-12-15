import collections,csv,hashlib,json,os,platform,re,subprocess,sys
from pathlib import Path
src,work=map(Path,sys.argv[1:])
crate=src.name
k=(work/(crate+'.lsrk')).read_text()
ref=(work/'vectors.tsv').read_bytes()
counts=collections.Counter(line.split('\t')[0] for line in ref.decode().splitlines())
sites={}
for target in ['native64','wasm32']:
 d=json.loads((work/(target+'.json')).read_text())
 assert d['ok'] and d['verification_mode']=='lean4' and d['lean_certify_ok']
 sites[target]={'approved':d['lean_approved_sites'],'residual':d['lean_total_sites']-d['lean_approved_sites']}
n=int(re.search(r'(\d+)/\1 passed',(work/'test.log').read_text())[1])
assert n>0
refused=[]
for line in (src/'oracle/mutations.tsv').read_text().splitlines():
 name,old,new=line.split('\t')
 assert old in k and old!=new,name
 path=work/'mutant.lsrk'
 path.write_text(k.replace(old,new,1))
 p=subprocess.run([os.environ['LASER'],'test',path,'--target=native64'],capture_output=True,text=True)
 result=p.stdout+p.stderr
 (work/(name+'.log')).write_text(result)
 if not p.returncode or 'FAIL test_'+crate not in result:
  raise SystemExit(name+' did not produce a failing test\n'+result[:800])
 refused.append(name)
 print(name,'refused',flush=True)
evidence={'crate':crate,'exact3_pin':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f',
 'compiler_pin':os.environ['PIN'],
 'host':platform.platform(),'command':'bash check.sh',
 'rungs':{
 '1':{'commands':['laser verify --lean --target={native64,wasm32}','laser build --release --lean --target={native64,wasm32}'],'sites':sites},
 '2':{'commands':['cargo build --offline --locked --release -p exact-'+crate,'rustc oracle/vectors.rs and run harvest','cargo test --locked --offline --release -p exact-vector --test lowering --no-run','rustc oracle/plans.rs and run plans','rustc oracle/boundaries.rs and run boundaries (cargo metadata --offline)','laser test --target=native64','node (Wasm test exports)','rustc oracle/check.rs and run check','laser test mutant.lsrk --target=native64'],
 'vectors':counts,'vectors_sha256':hashlib.sha256(ref).hexdigest(),'three_arm_tests':n,'wasm_tests':int((work/'wasm.log').read_text().split()[0]),'native_differential':(work/'diff.log').read_text().splitlines(),'mutations_refused':refused},
 '3':{'commands':[],'tests':0,'status':'not claimed'}}}
assert evidence['rungs']['2']['wasm_tests']==n
if os.environ.get('KPORT'): assert (Path(os.environ['KPORT'])/'compiler-pin').read_text().strip()==evidence['compiler_pin'], "compiler changed during check"
integration={'commands':[],'passed':{},'ignored':{},'bypassed':['record.rs (wire, geometry, dash budget)', 'lib.rs (catalogue after lowering)','lower.rs (view box, aspect, length, dashes, path data, templates, shapes, transforms)']}
for package in ['exact-'+crate,os.environ['DEPENDENT']]:
 log=(work/(package+'.integration')).read_text()
 integration['commands'].append('cargo test --offline --locked -p '+package+' (oracle/adapter/run.sh)')
 for state in ['passed','ignored']:
  integration[state][package]=sum(map(int,re.findall(r'test result: ok\..*?([0-9]+) '+state,log)))
 assert integration['passed'][package]>0 and 'test result: FAILED' not in log
evidence['rungs']['3']=integration
(src/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
