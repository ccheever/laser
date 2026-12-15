import json,os,pathlib,platform,re,sys,subprocess
P=pathlib.Path
root=P(os.environ['LANE_ROOT'])
path=P('evidence.json')
if sys.argv[1]=='start':
 data={'rust':'fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f','laser':(P(os.environ['KPORT'])/'compiler-pin').read_text().strip(),
       'host':platform.platform(),'crate':P.cwd().name,'checks':[],'passed':False}
else:
 data=json.loads(path.read_text())
 if sys.argv[1]=='finish':
  pin=(P(os.environ['KPORT'])/'compiler-pin').read_text().strip()
  data['passed']=bool(data['checks']) and all(c['exit']==0 for c in data['checks']) and pin==data['laser']
  if pin!=data['laser']:data['final_laser']=pin
 else:
  data['passed']=False
  rung=int(sys.argv[1])
  cmd=sys.argv[2:]
  p=subprocess.run(cmd,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
  log=p.stdout
  checks=re.findall(r'^.*(?:passed \(Native|test result:|sites approved by Lean|wasm vectors passed|built .*wasm32|vectors matched|selectors matched|families matched|mutation refused|Pilot unique|traces matched|cases matched|numbered vectors|generated vectors).*$',
                    log,re.M)
  print(*checks,sep='\n')
  record={'rung':rung,'command':' '.join(cmd).replace(str(root),'$LANE_ROOT'),'exit':p.returncode,'counts':[x.replace(str(root),'$LANE_ROOT') for x in checks]}
  if p.returncode:
   print(log[-3000:])
   record['failure']=log[-3000:]
  data['checks'].append(record)
path.write_text(json.dumps(data,indent=2)+'\n')
if sys.argv[1] not in ('start','finish'):sys.exit(p.returncode)
if sys.argv[1]=='finish' and not data['passed']:sys.exit('failed check or compiler pin changed during run')
