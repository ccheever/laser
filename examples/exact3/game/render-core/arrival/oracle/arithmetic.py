"""Build the stock arithmetic and the live ABI bridge with independent flags."""
import json
import os
from pathlib import Path
import original

def compare(run,work,rust,focused):
    original.prepare(work,rust/'game/render-core/src')
    source=(work/'original.rs').read_text()
    (work/'arithmetic.rs').write_text(source[source.index('fn capacity'):source.index('struct Renderer')]+
                                     source[source.index('struct Counters'):])
    os.environ['OUT_DIR']=str(work)
    results=[]
    for debug in ('yes','no'):
        for checks in ('yes','no'):
            run('rustc','--edition=2021','-O','-Cdebug-assertions='+debug,'-Coverflow-checks='+checks,
                Path(__file__).with_name('overflow.rs').resolve(),'-Lnative='+str(work),'-lstatic=joined',
                '-o',work/'overflow',cwd=rust/'game')
            expected=1000 if focused else 250000
            edges,n=map(int,run('./overflow',str(expected)).split())
            assert (edges,n)==(358,expected)
            results.append(dict(debug=debug,overflow=checks,boundaries=edges,capacity=n,publication=n))
    print('Compared asset arithmetic',results,flush=True)
    (work/'arithmetic.json').write_text(json.dumps(results))
