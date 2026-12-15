from harvest import cargo,prepare,src,tree,work,env,flags,package
from adapter.install import install,link
from pathlib import Path as P

def bridge():
    prepare()
    link(tree,work/'abi')
    install(src)
    for name in ('native_views','wave2_image_sizes'):
        rel='engine/core-engine/tests/'+name+'.rs'
        assert (tree/rel).read_bytes()==(P(env['RUST_TREE'])/rel).read_bytes()

def run(short=False):
    bridge()
    results={}
    for key,opts in [('assigned',['exact-core-engine','--test','wave2_image_sizes','--test','native_views']),
                     ('library',['exact-core-engine','--lib']),('dependent',['exact-engine-worker']),
                     ('engine',['exact-core-engine'])]:
        results[key]=cargo('adapter_'+key,*opts)
        if short and results[key]['exit']: break
    return dict(flags=flags,results=results)

if __name__=='__main__':
    print(run(True))
