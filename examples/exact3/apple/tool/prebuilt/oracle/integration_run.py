import os,sys,json
from pathlib import Path
import integration

tool_args=['--lib','--','--test-threads=1','--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not']

def run(w):
    jobs=[
        ('macos','exact-macos',['--lib','--','--test-threads=1']),
        ('resident','exact-apple-tool',['--test','resident','--test','resident_sources','--','--test-threads=1']),
        ('tool','exact-apple-tool',tool_args)]
    results={}
    for name,package,args in jobs:
        results[name]=integration.suite(w,package,args,name)
        (w/'suites.json').write_text(json.dumps(results,indent=2)+'\n')
    return results
if __name__=='__main__':
    results=run(Path(os.environ['TMPDIR']))
    sys.exit(int(any(v['exit'] for v in results.values())))
