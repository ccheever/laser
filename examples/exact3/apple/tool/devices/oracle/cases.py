def flag(x):
    return str(x).lower()


def output(call, expected, lit, status=None):
    n = len(expected.encode())
    check = str(n) if status is None else str((status<<32)+n)
    return (f"var d: FixedArray[u8,{max(1,n)}]=fixed_new()\n"
            f"let got={call}, edit d: d.as_mut_slice())\n"
            f"return got=={check} and d.as_slice().eq_at(0,{lit(expected)})")


def case(kind, row, lit):
    if kind == "pin":
        raw, runtime, device, tag, expected = row
        return output(f"at_simulator_pin_validate(s: {lit(raw)}, runtime: {lit(runtime)}, device: {lit(device)}",expected,lit,tag)
    if kind == "constant":
        runtime, expected = row
        return output(f"at_pin(runtime: {flag(runtime)}",expected,lit)
    if kind == "log":
        pid, expected = row
        return output(f"at_log_predicate(present: {flag(pid is not None)}, pid: {pid or 0}",expected,lit)
    if kind == "model":
        name, ty, state, phone, booted = row
        return f"return at_is_iphone(name: {lit(name)}, device_type: {lit(ty)})=={flag(phone)} and at_is_booted({lit(state)})=={flag(booted)}"
    if kind == "version":
        s, v, label = row
        body = "var triple: FixedArray[u32,3]=fixed_new()\n"
        body += f"if at_parse_ios_version(s: {lit(s)}, edit triple: triple.as_mut_slice())!={flag(v is not None)}: return false\n"
        if v:
            body += f"if triple[0]!={v[0]} or triple[1]!={v[1]} or triple[2]!={v[2]}: return false\n"
        return body + output(f"at_os_label(s: {lit(s)}",label,lit)
    raise ValueError(kind)
