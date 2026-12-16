"""Exercise one positive baked plan after the normal linked build."""
import json,os,subprocess
from pathlib import Path
from results import runner,environment,totals


def probe(work):
    tree=work/'workspace'
    src=tree/'web/src/markup-row.rs'
    original=src.read_bytes()
    assert b'crate::shapes_bridge::project(' in original
    trace=work/'projection.calls'
    trace.write_bytes(b'')
    log=work/'projection.log'
    try:
        src.write_bytes(original+b'\n'+Path('row/linked.rs').read_bytes())
        cmd=runner()+['cargo','test','--offline','--locked','--manifest-path',str(tree/'Cargo.toml'),
                      '-p','exact-static-web','--lib','--','--exact','markup::row::projected_baked_values']
        with log.open('w') as f:
            code=subprocess.run(cmd,env=dict(environment(),WEB_SHAPES_COMPLETED=str(trace)),
                                stdout=f,stderr=subprocess.STDOUT).returncode
    finally:
        src.write_bytes(original)
    result=dict(index_calls=trace.read_bytes().count(73),index_reads=trace.read_bytes().count(201),
                **totals(log.read_text()),exit=code,value_projections=trace.read_bytes().count(71),
                compiler=os.environ['K_PIN'],test='markup::row::projected_baked_values')
    print(result)
    assert result["index_calls"]==result["index_reads"]==5
    assert not code and result['passed']==1 and result['value_projections']==1
    Path('row/linked.json').write_text(json.dumps(result,indent=2)+'\n')


if __name__=='__main__':
    probe(Path(os.environ['TMPDIR']))
