from pathlib import Path
import runpy
here=Path(__file__).parent
def install(work,record,extra=False):
    if not record and not extra:return
    if record:runpy.run_path("frame/oracle/overlay.py")["install"](work,True,False)
    checks=work/"layout/block/tests/bounded_runs/checks.rs"
    original=checks.read_text()
    expr="*fold(&readings.iter().map(reading).collect::<Vec<_>>())\n        .last()\n        .unwrap()"
    assert original.count(expr)==1
    checks.write_text(original.replace(expr,"let result="+expr+";audit_fixture(&result);result"))
    p=work/"layout/block/tests/bounded_runs.rs"
    code=p.read_text()
    mark="    let mut failures = vec![];"
    assert code.count(mark)==1
    code=code.replace(mark,"    for entry in runs{audit_fixture(entry);for cause in awaited.values(){for i in 0..entry.passes{audit_run(entry,&cause.witness,cause.asked,i)}}}\n"+mark)
    code+="\n"+(here/"reading.rs").read_text()
    if record:
        code+="\nfn publish(r:&[u32;64],d:&[u32;16]){lb_native::record_packet(r,d)}\n"
    else:
        code+="\n"+(here/"adapter/audit.rs").read_text()
    p.write_text(code)
