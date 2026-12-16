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
sys.dont_write_bytecode=True
from witness import mutations
from private import regressions
refused=mutations(src,work,k)
evidence={'crate':crate,'exact3_pin':os.environ['EXACT3_PIN'],
 'compiler_pin':os.environ['PIN'],'rustc':subprocess.check_output(['rustc','--version'],text=True).strip(),
 'host':platform.platform(),'command':'bash check.sh',
 'rungs':{
 '1':{'commands':['laser verify --lean --target={native64,wasm32}','laser build --release --lean --target={native64,wasm32}'],'sites':sites},
 '2':{'commands':['cargo build --offline --locked --release -p exact-'+crate,'rustc oracle/vectors.rs and run harvest','laser test --target=native64','node (Wasm test exports)','rustc oracle/check.rs and run check','laser test mutant.lsrk --target=native64 (original family, mutant, full suite on survival)'],
 'vectors':counts,'vectors_sha256':hashlib.sha256(ref).hexdigest(),'three_arm_tests':n,'wasm_tests':int((work/'wasm.log').read_text().split()[0]),'native_differential':(work/'diff.log').read_text().splitlines(),'mutations_refused':refused},
 '3':{'commands':[],'tests':0,'status':'not claimed'}}}
assert evidence['rungs']['2']['wasm_tests']==n
math={}
assert any(' generated inputs each:' in line and int(line.split()[0]) >= 1000000 for line in evidence['rungs']['2']['native_differential'])
for line in (work/'math.log').read_text().splitlines():
 if not line.startswith('math\t'): continue
 _,name,ulp,count=line.split('\t')
 count=int(count)
 group=math.setdefault(name,dict(inputs=0,differing=0,max_ulp=0,class_mismatch=0))
 group['inputs']+=count
 if ulp!='0': group['differing']+=count
 if ulp=='class': group['class_mismatch']+=count
 else: group['max_ulp']=max(group['max_ulp'],int(ulp))
assert math
evidence['platform_comparison']={'reference':'libm 0.2.16','platform':platform.platform(),'operations':math}
evidence['rungs']['2']['commands'].insert(0,'python3 oracle/workspace.py reference '+crate)
integration={'commands':[],'passed':{},'ignored':{},'bypassed':['seam.rs', 'lib.rs (default frame, composite extent, causes, error display, CSS parse and serialization in context)', 'context.rs (pen and dash state, FIFO colours, object IDs, paint opcodes, gradients, rotation and sealing)', 'context/image.rs (image key index, table, repetition, pattern transforms, array validation, image clipping and put including sRGB and P3)', 'context/text.rs (keywords, spacing, measure request, font publication, position)', 'outline.rs', 'path2d.rs (parser, commands, append, paint)', 'geom.rs (matrix methods and curves)', 'font.rs (parsing, serialization, preparation and measurement)', 'list.rs (writer, records, text, validation, diagnostics and describe)']}
for package in ['exact-'+crate,os.environ['DEPENDENT']]:
 log=(work/(package+'.integration')).read_text()
 integration['commands'].append('cargo test --offline --locked -p '+package+' (oracle/adapter/run.sh)')
 for state in ['passed','ignored']:
  integration[state][package]=sum(map(int,re.findall(r'test result: ok\..*?([0-9]+) '+state,log)))
 assert integration['passed'][package]>0 and 'test result: FAILED' not in log
assert 'test port_probe::compare_original ... ok' in (work/('exact-'+crate+'.integration')).read_text()
integration['supplemental_in_passed']=['port_probe::compare_original']
integration['commands'].append('python3 oracle/trace.py verify '+crate+' (one seeded early return per site)')
integration['bypass_faults']=json.loads((work/'trace.json').read_text())
tests=(work/('exact-'+crate+'.integration')).read_text()
integration['contract_in_passed']=re.findall(r'^test (\S*port_contract::\S+) \.\.\. ok$',tests,re.M)
assert integration['contract_in_passed']
integration['original_passed']=dict(integration['passed'])
integration['original_passed']['exact-'+crate]-=len(integration['supplemental_in_passed'])+len(integration['contract_in_passed'])
integration['supplemental_only_sites']=[k for k,v in integration['bypass_faults'].items() if v['source']=='supplemental']
evidence['rungs']['3']=integration
evidence['private_regressions']=regressions(src,work,k)
sweep=(work/'sweep.log').read_text().splitlines()[-1].split()
evidence['mutation_sweep']={'command':'python3 oracle/sweep_hash.py verify','rows':int(sweep[0]),'hashes_current':int(sweep[3]),'problems':int(sweep[6])}
shared=re.search(r'(\d+)/\1 passed',(work/'shared.log').read_text())
evidence['shared']={'command':'laser test shared/list_tests.lsrk','three_arm_tests':int(shared[1]),'lend_vectors':counts['lend']}
(work/'evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
