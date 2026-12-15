def instrument(src):
    p=src/"closed.rs"
    s=p.read_text()
    for key in ("closed_attr_ok", "is_closed_candidate"):
        s=s.replace("fn "+key+"(","pub(crate) fn "+key+"(")
    trigger="if is_closed_candidate(file, c, ct) {"
    assert s.count(trigger)==1
    s=s.replace(trigger,"crate::harvest::eligibility::request(ci);"+trigger)
    p.write_text(s)
