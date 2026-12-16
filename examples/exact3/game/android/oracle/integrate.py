from collections import Counter
import os
import platform
import re
import subprocess
from pathlib import Path
from adapter.prepare import prepare
from alsa import audio

def integrated(work, evidence):
    target=Path(os.environ['CARGO_TARGET_DIR']).resolve()
    if platform.system()=='Linux':
        audio(target/'alsa')
    game=prepare(work)
    results={}
    for features in ['--all-features','--no-default-features']:
        cmd=['cargo','test','--offline','--locked',features,'-p','exact-game-android','-p','exact-game-android-surface','-p','exact-game-android-surface-ffi','--no-fail-fast','--','--test-threads=1','--show-output']
        evidence['commands'].append(' '.join(cmd))
        log=work/(features+'.log')
        with log.open('w') as stream:
            result=subprocess.run(cmd,cwd=game,stdout=stream,stderr=subprocess.STDOUT)
        output=log.read_text()
        if result.returncode:
            print(output[-3000:])
            raise RuntimeError(str(log))
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',output)
        assert counts and sum(int(c[0]) for c in counts)
        results[features]=dict(passed=sum(int(c[0]) for c in counts),ignored=sum(int(c[2]) for c in counts),
                                not_run=Counter(s[s.index('not run'):] for s in output.splitlines() if 'not run' in s),
                                passed_by_binary=[int(c[0]) for c in counts])
        if (work/'reference.trace').exists():
            from cli import capture, cases
            # Re-select this workspace's executable after the reference build.
            cmd=['cargo','build','--offline','--locked',features,'-p','exact-game-android','--example','bake_shaders']
            evidence['commands'].append(' '.join(cmd))
            with log.open('a') as stream:
                subprocess.run(cmd,cwd=game,stdout=stream,stderr=subprocess.STDOUT,check=True)
            assert capture(work,features)==(work/'bake.bin').read_bytes()
            assert (work/(features+'.trace')).read_bytes()==(work/'reference.trace').read_bytes()
            results[features]['example']=len(cases)
        print(features,results[features]['passed'],flush=True)
    evidence['mixed_tests']=results
    evidence['dependent']='Both Android-only packages have no tests. Rung 3 unavailable.'
