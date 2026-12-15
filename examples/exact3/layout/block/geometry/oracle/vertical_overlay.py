from pathlib import Path
here=Path(__file__).resolve().parent


def vertical(work,record,integrated=False):
    p=work/"layout/block/src/logical.rs"
    s=p.read_text()
    for name,call,report in [
        ("finalize_vertical_flow","lb_flow_input(writing,parent_physical,children,pending_oof,arena,tree)",
         "lb_flow_record(input.0,children,pending_oof);"),
        ("rebuild_vertical_overflow_and_scroll","lb_overflow_input(writing,style,parent_physical,children,arena,tree)",
         "lb_overflow_record(input,v.0,v.1.as_deref());"),
    ]:
        start=s.index("{",s.index("fn "+name+"("))+1
        end=s.index("\n}",start)
        if record:
            body="let input="+call+"; let v=(||{"+s[start:end]+"\n})();"+report+"v"
        elif name=="finalize_vertical_flow":
            body='eprintln!("lb-native vertical_flow");lb_flow_apply('+call+",children,pending_oof)"
        else:
            body='eprintln!("lb-native vertical_overflow");lb_overflow_apply('+call+")"
        s=s[:start]+body+s[end:]
    if not integrated: s+="\n"+(here/"adapter/vertical_input.rs").read_text()
    s+=(here/("vertical_record.rs" if record else "adapter/vertical.rs")).read_text()
    p.write_text(s)
