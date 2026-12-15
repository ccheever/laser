cfg='exact_'+name+'_delivery_refusals'
delivery=env.copy()
delivery['RUSTFLAGS']+=' --cfg '+cfg
cmd=['cargo','test','--offline','--locked','-p','exact-game-'+name,'--test','delivery_refusals']
result=subprocess.run(cmd,cwd=game,env=delivery,capture_output=True,text=True)
(s/'delivery.log').write_text(result.stdout+result.stderr)
if result.returncode: raise RuntimeError(result.stdout[-1200:]+result.stderr[-900:])
n=int(re.search(r'test result: ok. (\d+) passed',result.stdout)[1])
assert n>0
stats['delivery']=dict(command='RUSTFLAGS="'+delivery['RUSTFLAGS']+'" '+' '.join(cmd),passed=n,ignored=0)
