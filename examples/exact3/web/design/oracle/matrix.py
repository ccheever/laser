"""Run the varying mechanism case in isolation and check the same link's tracer."""
from suites import dest, edits, execute, install, root, stage_tree, tree, work
import json

def run():
    case=['--test','mechanism_matrix','--','--exact','every_mechanism_and_pair_publishes']
    stage_tree()
    results={'stock':execute('matrix-stock',extra=case)}
    edits()
    install(tree,dest)
    results['linked']=execute('matrix-linked',True,extra=case)
    results['positive_control']=execute('matrix-control',True,extra=['--test','token_shape'])
    for label in ['matrix-linked','matrix-control']:
        trace=work/(label+'.trace')
        results[label+'_sites']=sorted(set(trace.read_text().splitlines())) if trace.exists() else []
    assert results['matrix-control_sites'] and results['positive_control']['exit']==0
    for label in ['stock','linked']:
        arm=results[label]
        assert arm['binaries']==1 and arm['passed']+arm['failed']==1
    (root/'oracle/matrix.json').write_text(json.dumps(results,indent=2)+'\n')

if __name__=='__main__': run()
