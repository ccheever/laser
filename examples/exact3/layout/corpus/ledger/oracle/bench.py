import toolchain
from group import OUT, native, production, compile_oracle, json, os, run
from source import folder, read, pack, bridge
from inputs import imports

path=OUT/'ledger.lsrk'
path.write_text(imports+production('ledger'))
native(path)
exe=compile_oracle('ledger_bench','mod adapter {'+read('adapter')+pack+bridge()+'}\n'+read('bench'),libraries=['ledger'])
# Separate children give an independent peak per arm, including the shared input.
samples=[]
for i in range(5):
    pair={}
    for arm in (['rust','k'] if i%2==0 else ['k','rust']):
        probe="""import resource,subprocess,sys
print(subprocess.check_output(sys.argv[1:]).decode().strip(), resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss)
"""
        import subprocess,sys
        n,t,d,rss=map(int,subprocess.check_output([sys.executable,'-c',probe,exe,arm]).split())
        if not samples and not pair: reference=(n,d)
        assert reference==(n,d)
        pair[arm]=dict(ns=t,peak_rss_native_units=rss)
    print(pair)
    samples.append(pair)
(folder.parent/'bench.json').write_text(json.dumps(dict(workload='strata with packing',trees=n,checksum=d,
    compiler=os.environ['K_PIN'],rustc=run('rustc','--version').decode().strip(),uptime=run('uptime').decode().strip(),
    samples=samples),indent=2)+'\n')
