"""Run a copied implementation against the committed vectors of its module."""
from pathlib import Path
import lzma
import os
import sys
import tempfile
import resource

# A deleted loop increment must not leave a native child spinning.
resource.setrlimit(resource.RLIMIT_CPU, (24, 25))

os.environ['TMPDIR']=tempfile.mkdtemp(prefix='mutant-',dir=os.environ['TMPDIR'])
from check import layout,join,generate,replay,test,build_owner,owner_test

module=sys.argv[1]
base=Path('vendor/base')
parts={'geometry':['fields','cursor','number'],'ranges':['fields','cursor','text'],
       'box_page':['fields','cursor','text','radix','pull'],
       'scroll_hosts':['text','radix','pull'],'measurements':[]}
production=join([base/(f+'.lsrk') for f in parts[module]]+['shared.lsrk','frames/'+module+'.lsrk'])
if module in ('scroll_hosts','measurements'): production=layout()+production
if module=='measurements':
    build_owner(production)
    owner_test()
    production=production.split('owner LcMeasurements:')[0]
    suite=Path('oracle/measurements.lsrk').read_text()
elif module=='geometry':
    suite=replay(lzma.decompress(Path('oracle/geometry.tsv.xz').read_bytes()))[0]
else:
    suite=generate({'box_page':'pages','scroll_hosts':'scroll'}.get(module,module))
print(test(production+'\n'+suite,suite.count('pub fn test_')))
