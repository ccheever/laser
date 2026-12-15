"""Time a complete publication in the unmodified libtest. No adoption gate."""
import json, os, re, shutil, statistics, subprocess, sys, time
from pathlib import Path

case = 'output::tests::identical_artifacts_share_brotli_measurement'
build = ['cargo','test','--offline','--locked','--lib','-p','exact-static-web',
         '--no-run','--message-format=json']

def binary(tree, destination, env):
    log = subprocess.check_output(build, cwd=tree, env=env, text=True)
    items = [json.loads(line) for line in log.splitlines()]
    [path] = [item['executable'] for item in items
              if item.get('executable') and item.get('profile',{}).get('test')]
    shutil.copy2(path, destination)
    return destination

def compare(stock, mixed, out):
    env = dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_NET_OFFLINE='true')
    env.pop('WEB_OUTPUT_TRACE', None)
    trees = {'rust':stock,'mixed':mixed}
    bins = {key:binary(tree,out/('measure-'+key),env) for key,tree in trees.items()}
    def sample(key):
        args = ['/usr/bin/time','-l' if sys.platform=='darwin' else '-v',
                bins[key],'--exact',case,'--test-threads=1']
        start = time.perf_counter_ns()
        result = subprocess.run(args, text=True, capture_output=True, check=True,
                                cwd=trees[key]/'web', env=env)
        ns = time.perf_counter_ns() - start
        assert '1 passed; 0 failed;' in result.stdout
        if sys.platform=='darwin':
            seconds = float(re.search(r'([0-9.]+) real',result.stderr)[1])
            rss = int(re.search(r'(\d+)\s+maximum resident',result.stderr)[1])
        else:
            elapsed = re.search(r'Elapsed .*: ([\d.:]+)',result.stderr)[1]
            seconds = sum(float(x)*60**i for i,x in enumerate(reversed(elapsed.split(':'))))
            rss = 1024*int(re.search(r'Maximum resident set size \(kbytes\): (\d+)',result.stderr)[1])
        return dict(ns=ns,seconds=seconds,rss_bytes=rss)
    for key in trees: sample(key)
    pairs=[]
    for i in range(9):
        order = ['rust','mixed'] if i%2 else ['mixed','rust']
        pair = {key:sample(key) for key in order}
        pair['control']=sample('rust')
        pairs.append(pair)
        print(pair,flush=True)
    report=dict(case=case,build=build,profile='Unoptimized Rust test binary, release K',
                pairs=pairs,median_rss={key:statistics.median(row[key]['rss_bytes'] for row in pairs)
                                      for key in pairs[0]})
    Path('publication-baseline.json').write_text(json.dumps(report,indent=2)+'\n')

if __name__=='__main__':
    compare(Path(sys.argv[1]),Path(sys.argv[2]),Path(os.environ['TMPDIR']))
