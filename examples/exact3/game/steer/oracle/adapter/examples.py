# Also exercise both opt-in school measurements and the native example entry.
for key,args in [('school_measurements',['test','--test','steer','--','--ignored','--test-threads=1']),('native_digest',['run','--example','steer_digest'])]:
    cmd=['cargo',args[0],'--offline','--locked','-p','exact-game-steer',*args[1:]]
    result=subprocess.run(cmd,cwd=game,env=env,capture_output=True,text=True)
    (s/(key+'.log')).write_text(result.stdout+result.stderr)
    assert result.returncode==0,result.stderr[-1000:]
    if key=='native_digest': assert result.stdout.strip()=='0x266073a91a09ee08',result.stdout
    else: assert '2 passed; 0 failed' in result.stdout,result.stdout
    stats[key]=dict(command=' '.join(cmd),passed=1 if key=='native_digest' else 2,ignored=0)
