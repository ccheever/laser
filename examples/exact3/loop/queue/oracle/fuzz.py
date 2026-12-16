from check import work,run,shutil,root,json

def generated():
    dest=work/'reference'
    examples=dest/'loop/examples'
    sub=examples/'compiled'
    sub.mkdir(exist_ok=True)
    shutil.copy('oracle/fuzz.rs',examples/'queue_fuzz.rs')
    shutil.copy(work/'build/abi/queue.rs',sub)
    log=run(['cargo','rustc','--locked','--offline','-p','exact-loop','--release','--example','queue_fuzz','--message-format=json','--','-L',work/'build','-lstatic=queue'],dest)
    binary,=[x['executable'] for x in map(json.loads,log.splitlines()) if x.get('executable') and x.get('target',{}).get('name')=='queue_fuzz']
    return int(run([binary],dest))
