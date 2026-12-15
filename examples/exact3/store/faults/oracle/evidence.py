import json,os,pathlib,platform,re,sys,subprocess
P=pathlib.Path
root=P(os.environ['S']).parent
def revision(tree):
 p=subprocess.run(['git','-C',str(tree),'rev-parse','HEAD'],capture_output=True,text=True)
 return p.stdout.strip() if p.returncode==0 else None

def compiler():
 # WORKAROUNDS R3: the pin the environment names is the compiler that ran.
 # The checkout the executable sits in is recorded beside it when it is one.
 return os.environ.get('K_PIN') or os.environ.get('LASER_PIN') or revision(P(os.environ['LASER']).resolve().parent)

def checkout():
 return revision(P(os.environ['LASER']).resolve().parent)

def rustc():
 return subprocess.check_output(['rustc','--version'],text=True).strip()

def cargo():
 return subprocess.check_output(['cargo','--version'],text=True).strip()

def portable(s):
 return s.replace(str(root),'$CARGO_TARGET_DIR').replace(os.environ['LASER'],'$LASER')
# The committed record is the record of the last run, written as it runs.
path=P(__file__).resolve().parent.parent/'evidence.json'
if sys.argv[1]=='start':
 data={'rust':revision(os.environ['RUST_TREE']) or os.environ.get('EXACT3_PIN'), 'rustc':rustc(),'cargo':cargo(),'laser':compiler(),'laser_checkout':checkout(),
       'host':platform.platform(),'crate':P.cwd().name,'checks':[],'passed':False}
else:
 data=json.loads(path.read_text())
 if sys.argv[1]=='finish':
  pin=compiler()
  data['passed']=bool(data['checks']) and all(c['exit']==0 for c in data['checks']) and pin==data['laser'] and rustc()==data['rustc']
  if pin!=data['laser']:data['final_laser']=pin
 else:
  data['passed']=False
  rung=int(sys.argv[1])
  cmd=sys.argv[2:]
  p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
  log=p.stdout
  checks=re.findall(r'^.*(?:passed \(Native|test result:|sites approved by Lean|wasm vectors passed|built .*wasm32|vectors matched|selectors matched|families matched|mutation refused|Pilot unique|traces matched|cases matched|generated vectors|passing log over|limit tests matched|committed vectors matched|seeded faults refused|base_case matched|R9: |skipped K).*$',
                    log,re.M)
  print(*checks,sep='\n')
  record={'rung':rung,'command':portable(' '.join(cmd)),'exit':p.returncode,'counts':[portable(x) for x in checks]}
  if p.returncode:
   print(log[-3000:])
   record['failure']=log[-3000:]
  # The independent integration runs may finish while a differential runs.
  import fcntl
  lock=(P(os.environ['S'])/'evidence.lock').open('w')
  fcntl.flock(lock,fcntl.LOCK_EX)
  data=json.loads(path.read_text())
  data['passed']=False
  data['checks'].append(record)
tmp=path.with_suffix('.tmp')
tmp.write_text(json.dumps(data,indent=2)+'\n')
tmp.replace(path)
if sys.argv[1] not in ('start','finish'):sys.exit(p.returncode)
if sys.argv[1]=='finish' and not data['passed']:sys.exit('failed check or compiler pin changed during run')
