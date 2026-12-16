from pathlib import Path
import re,os
def results():
    s=Path(os.environ['S'])
    report={}
    for name in ['exact-gpu-bake','exact-gpu-painter']+(['compiler'] if os.uname().sysname=='Darwin' else []):
        log=(s/(name+'.log')).read_text()
        groups=re.findall(r'test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;',log)
        assert groups and 'test result: FAILED' not in log
        passed,ignored=map(sum,zip(*[(int(a),int(b)) for a,b in groups]))
        assert passed>0
        report[name]=dict(passed=passed,ignored=ignored)
    return dict(command='bash oracle/adapter/run.sh',mixed=True,tests=report)
