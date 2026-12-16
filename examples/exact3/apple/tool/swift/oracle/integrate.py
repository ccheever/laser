from pathlib import Path
import re,os,shutil,subprocess
from adapter.install import install,closing,base

def suite(copy,work,package,label,options,filters=(),path=None):
    cmd=['cargo','test','--offline','--locked','--no-fail-fast','-p',package,*options,'--','--test-threads=1',*filters]
    print(' '.join(cmd),flush=True)
    env=dict(os.environ,SWIFT_LIB=str(work),CLANG_MODULE_CACHE_PATH=str(work/'clang'),
             SWIFT_MODULECACHE_PATH=str(work/'swiftcache'))
    env.pop('SDKROOT',None)
    if path: env['PATH']=path
    if package=="exact-macos" and os.environ.get("LANE_ROOT"):
        env["TMPDIR"]=str(Path(os.environ["LANE_ROOT"])/"scratch")
    log=work/(label+'.log')
    with log.open('w') as f:
        result=subprocess.run(cmd,cwd=copy,env=env,stdout=f,stderr=subprocess.STDOUT)
    output=log.read_text()
    totals=re.findall(r'^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out',output,re.M)
    # Nested world fixtures also print test summaries. Count the outer library only.
    if '--lib' in options: totals=totals[-1:]
    item=dict(command=' '.join(cmd),label=label,exit=result.returncode,passed=sum(int(row[0]) for row in totals),
              failed=sum(int(row[1]) for row in totals),summaries=totals)
    item.update(step=label,reference=label.startswith('stock'),ignored=sum(int(row[2]) for row in totals),
                filtered=sum(int(row[4]) for row in totals))
    item['failed_names']=sorted(re.findall(r'^---- (\S+) stdout ----$',output,re.M))
    if result.returncode or item['passed']==0:
        failures=re.findall(r'^test .*? \.\.\. FAILED$|^.*Swift has [^\n]*|ApplierApply\.swift:\d+:\d+: error: [^\\\n]+',output,re.M)
        item['failures']=list(dict.fromkeys(line.replace(str(work),'WORK') for line in failures)) or [output[-1600:].replace(str(work),'WORK')]
    print(item,flush=True)
    return item

def linked(tree,copy,tool,work,run):
    shutil.copyfile('oracle/adapter/constants.rs',work/'constants.rs')
    install(tree,work,tool,run)
    # Every body exercised by the per-entry probes must be the body linked
    # into the unmodified tests, even if installation changes later.
    for module,tag in [('swift_hooks','swift'),('row_raster','row'),('sdui','sdui')]:
        source=(tool/'src/build'/(module+'.rs')).read_text()
        for part in (base/(tag+'.in')).read_text().strip('\n').split('\n\n'):
            name,body=part.split('\n',1)
            left=source.index('{',source.index('fn '+name+'('))
            assert source[left+1:closing(source,left)].strip()==body.strip(),name
    return suite(copy,work,'exact-apple-tool','linked',['--lib'],['build::swift_hooks::','build::sdui::'])

def rows(copy,work,label):
    if not (copy/'.git').exists():
        subprocess.run(['git','init','-q'],cwd=copy,check=True)
    # The live test can boot a shared device. Never count its no-device return.
    guard=work/'compile-only'
    guard.mkdir(exist_ok=True)
    blocked=guard/'device-request'
    blocked.unlink(missing_ok=True)
    xcrun=guard/'xcrun'
    actual=shutil.which('xcrun')
    assert actual
    xcrun.write_text(f"""#!/usr/bin/env python3
import os,sys
if 'simctl' in sys.argv[1:]:
    open({str(blocked)!r},'w').close()
    sys.exit(1)
os.execv({actual!r},[{actual!r},*sys.argv[1:]])
""")
    xcrun.chmod(0o755)
    result=suite(copy,work,'exact-apple-tool',label,
                 ['--test','row_raster_link','--test','row_raster_runtime','--test','row_raster_host_sim'],
                 path=str(guard)+os.pathsep+os.environ['PATH'])
    result['device_requested']=blocked.exists()
    if blocked.exists():
        result['exit']=result['exit'] or 1
        result.setdefault('failures',[]).append('Simulator access blocked. Live case unverified.')
        result['passed']=max(0,result['passed']-1)
    return result

def library(copy,work,label):
    return suite(copy,work,'exact-apple-tool',label,['--lib'],
                 ['--skip','terminating_an_exited_process_is_done_and_a_refused_signal_is_not'])

def stock(copy,work):
    hooks=suite(copy,work,'exact-apple-tool','stock',['--lib'],['build::swift_hooks::','build::sdui::'])
    return [hooks,rows(copy,work,'stock-rows'),suite(copy,work,'exact-macos','stock-macos',['--lib']),
            library(copy,work,'stock-library')]

def wider(copy,work):
    return [rows(copy,work,'rows'),suite(copy,work,'exact-macos','macos',['--lib']),
            library(copy,work,'library')]

def compare(checks):
    by_name={c['label']:c for c in checks}
    agreement={}
    for label in ('linked','rows','macos','library'):
        a=by_name['stock' if label=='linked' else 'stock-'+label]
        b=by_name[label]
        def valid(c):
            return (c['passed']>0 and len(c['summaries'])==(3 if label=='rows' else 1)
                    and c['failed']==len(c['failed_names']) and not c.get('device_requested')
                    and c['exit']==(101 if c['failed'] else 0))
        agreement[label]=(valid(a) and valid(b) and a['failed_names']==b['failed_names']
                          and a['summaries']==b['summaries'] and a['command']==b['command'])
        print('paired',label,agreement[label],a['failed_names'],b['failed_names'],flush=True)
    return agreement
