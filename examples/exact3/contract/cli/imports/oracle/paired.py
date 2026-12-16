"""Build a benchmark-only equivalent algorithm with the same input conversion."""
import re, sys
from group_runner import run, oracle, work

def paired():
    preamble=(work/'recovery.rs').read_text().split('fn observe(')[0]
    (work/'paired.rs').write_text(preamble+(oracle/'paired.rs').read_text())
    source=(work/'forward.rs').read_text()
    for old,new in [('k::cli_refused_join','crate::packed'),('k::cli_import_suppression','crate::validate')]:
        assert source.count(old)==1
        source=source.replace(old,new)
    (work/'matched.rs').write_text(source.replace('ids::cli_import_ids','crate::rust_ids'))
    args=(work/'recovery.args').read_text().splitlines()
    (work/'paired.args').write_text('\n'.join('paired.rs' if x=='recovery.rs' else
                                      'paired' if x=='recovery' else x for x in args)+'\n')
    run(2,'paired_build',['rustc','@paired.args'])
    print(run(2,'paired',['./paired']))
    if sys.platform=='darwin':
        for arm in range(5):
            trace=run(2,'peak_'+str(arm),['/usr/bin/time','-l','./paired',str(arm)])
            print(arm,re.search(r'(\d+)\s+maximum resident set size',trace)[1],'bytes')
