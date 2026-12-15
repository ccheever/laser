"""Check a mutated job, seed, or comparison module against its own traces."""
import os
from pathlib import Path
import resource
import tempfile
import sys
resource.setrlimit(resource.RLIMIT_CPU,(40,41))
with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as root:
    os.environ['TMPDIR']=root
    from run import comparisons,join,test
    from protocol import protocol
    sources=join(['vendor/base/digest.lsrk','compare.lsrk','seeds.lsrk','jobs.lsrk'])
    suite=comparisons()+'\n'+protocol()[0]
    print(test(sources+'\n'+suite,suite.count('pub fn test_')))
