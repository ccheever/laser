import json,os,pathlib,platform,re,sys,subprocess
P=pathlib.Path
root=P(os.environ['CARGO_TARGET_DIR'])
def compiler():
 if 'KPORT' in os.environ:
  pin=P(os.environ['KPORT'])/'compiler-pin'
  if pin.exists():return pin.read_text().strip()
 return os.environ.get('K_PIN') or os.environ.get('LASER_PIN') or subprocess.check_output(['git','-C',str(P(os.environ['LASER']).resolve().parent),'rev-parse','HEAD'],text=True).strip()
def portable(s):
 return s.replace(str(root),'$CARGO_TARGET_DIR').replace(os.environ['LASER'],'$LASER')
path=P('evidence.json')
if sys.argv[1]=='start':
 data={'rust':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f','laser':compiler(),
       'host':platform.platform(),'crate':P.cwd().name,'checks':[],'passed':False}
else:
 data=json.loads(path.read_text())
 if sys.argv[1]=='finish':
  pin=compiler()
  data['passed']=bool(data['checks']) and all(c['exit']==0 for c in data['checks']) and pin==data['laser']
  if pin!=data['laser']:data['final_laser']=pin
 else:
  data['passed']=False
  rung=int(sys.argv[1])
  cmd=sys.argv[2:]
  p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
  log=p.stdout
  checks=re.findall(r'^.*(?:passed \(Native|test result:|sites approved by Lean|wasm vectors passed|built .*wasm32|vectors matched|selectors matched|families matched|mutation refused|Pilot unique|traces matched|cases matched|generated vectors|passing log over).*$',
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
