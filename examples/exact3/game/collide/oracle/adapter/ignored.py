cmd=['cargo','test','--offline','--locked','-p','exact-game-collide','--tests','--','--ignored','--test-threads=1']
result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
(s/'ignored.log').write_text(result.stdout+result.stderr)
assert result.returncode==0,result.stderr[-1000:]
total=sum(map(int,re.findall(r'test result: ok. (\d+) passed',result.stdout)))
assert total==stats['exact-game-'+name]['ignored']
stats['opt_in']=dict(command=' '.join(cmd),passed=total,ignored=0)
