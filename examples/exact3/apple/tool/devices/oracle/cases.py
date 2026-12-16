def flag(x):
    return str(x).lower()


def output(call, expected, lit, status=None):
    n = len(expected.encode())
    check = str(n) if status is None else str((status<<32)+n)
    return (f"var d: FixedArray[u8,{max(1,n)}]=fixed_new()\n"
            f"let got={call}, edit d: d.as_mut_slice())\n"
            f"return got=={check} and d.as_slice().eq_at(0,{lit(expected)})")


def case(kind, row, lit):
    if kind in ("core","geometry"):
        s,expected=row
        return output(f"at_devices_{kind}(s: {lit(s)}",expected,lit)
    if kind == "wire":
        s,received,aborted,ok=row
        return f"return at_devices_wire(s: {lit(s)}, received: {received}, aborted: {aborted})=={flag(ok)}"
    if kind == "delivery":
        s,expected=row
        return output(f"at_devices_delivery(s: {lit(s)}",expected,lit)
    if kind == "fixture":
        s,name,message,aborted,expected=row
        return f"return at_devices_caught(s: {lit(s)}, fixture: {lit(name)}, message: {lit(message)}, aborted: {lit(aborted)})=={flag(expected)}"
    if kind in ("rulings","buttons"):
        s,seed,diagnostic,expected=row
        return f"return at_devices_diagnostic(s: {lit(s)}, seed: {lit(seed)}, diagnostic: {lit(diagnostic)})=={flag(expected)}"
    if kind == "url":
        s,live,start,url,expected=row
        return output(f"at_devices_url_trace(s: {lit(s)}, live: {flag(live)}, start: {lit(start)}, url: {lit(url)}",expected,lit)
    if kind == "range":
        s,source,ok=row
        return f"return at_devices_range(s: {lit(s)}, source: {lit(source)})=={flag(ok)}"
    if kind == "float":
        a,b,expected=row
        calls="".join(chr(k) for i in range(10) for k in (i,i+10))
        body="var a: FixedArray[f64,20]=fixed_new()\nvar b: FixedArray[f64,36]=fixed_new()\n"
        for key,values in [("a",a+b),("b",expected)]:
            for i,v in enumerate(values): body+=f"{key}[{i}]=f64_from_bits(0x{v:016x})\n"
        return body+f"return at_devices_pairs(samples: a.as_slice(), expected: b.as_slice(), order: {lit(calls)})"
    if kind == "pairs":
        order,by_arm=row
        calls="".join(chr(n+(10 if arm=="reference" else 0)) for arm,n in order)
        raw=by_arm["hello"]["samplesMs"]+by_arm["reference"]["samplesMs"]
        expected=[]
        for arm in ["hello","reference","difference"]:
            values=by_arm[arm]
            expected.extend(values["samplesMs"]+[values["medianMs"],values["spreadMs"]])
        body="var a: FixedArray[f64,20]=fixed_new()\nvar b: FixedArray[f64,36]=fixed_new()\n"
        for name,items in [("a",raw),("b",expected)]:
            for idx,x in enumerate(items): body+=f"{name}[{idx}]={float(x)}\n"
        return body+f"return at_devices_pairs(samples: a.as_slice(), expected: b.as_slice(), order: {lit(calls)})"
    if kind == "reader":
        s,expected=row
        return output(f"at_devices_reader(s: {lit(s)}",expected,lit)
    if kind == "qualify_panic":
        return f"var d: FixedArray[u8,256]=fixed_new()\nreturn at_devices_fixture(s: {lit(row[0])}, press: false, edit d: d.as_mut_slice())==0xfffffffe"
    if kind in ("press","qualify"):
        s,expected=row
        return output(f"at_devices_fixture(s: {lit(s)}, press: {flag(kind=='press')}",expected,lit)
    if kind in ("select","inventory","sort"):
        return selection(kind,row,lit)
    if kind == "lease":
        holder,device,expected=row
        return output(f"at_record_lease(holder: {lit(holder)}, device: {lit(device or '')}, present: {flag(device is not None)}, pid: 42, now: 100",expected,lit)
    if kind == "claim":
        held,expected=row
        return output(f'at_lease_refusal(path: b"work", error: b"exists", held: {lit(held or "")}, readable: {flag(held is not None)}',expected,lit)
    if kind == "booted":
        raw, runtime, device, id, tag, expected = row
        return output(f"at_simulator_pin_booted(s: {lit(raw)}, runtime: {lit(runtime)}, device: {lit(device)}, id: {lit(id)}",expected,lit,tag)
    if kind == "memory":
        id,raw,want = row
        body=f"var buf: FixedArray[u8,{len(raw.encode())}]=fixed_new()\n"
        body+=f"if at_write_remembered(udid: {lit(id)}, edit d: buf.as_mut_slice())!={len(raw.encode())} or not buf.as_slice().eq_at(0,{lit(raw)}): return false\n"
        return body+output(f"at_read_remembered(raw: {lit(raw)}",want or "",lit)
    if kind == "event":
        raw,tag,pid,message = row
        n=len(message.encode())
        body=f"var pid: FixedArray[i32,1]=fixed_new()\nvar d: FixedArray[u8,{max(n,1)}]=fixed_new()\n"
        body+=f'var code=at_events_next(s: {lit(raw)}, waiting: b"resize", received: true, edit pid: pid.as_mut_slice(), edit d: d.as_mut_slice())\n'
        body+='if code==12884901888: code=at_events_next(s: b"", waiting: b"resize", received: false, edit pid: pid.as_mut_slice(), edit d: d.as_mut_slice())\n'
        return body+f"return code=={(tag<<32)+n} and pid[0]=={pid} and d.as_slice().eq_at(0,{lit(message)})"
    if kind == "start":
        s,pid=row
        body="var pids: FixedArray[i32,1]=fixed_new()\n"
        body+=f"let code=at_simulator_start(answer: {lit(s)}, edit pids: pids.as_mut_slice(), used: 0)\n"
        return body+("return code==2 and pids[0]==0" if pid is None else f"return code==0 and as_i64(pids[0])=={pid}")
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


def ids_literal(ids):
    data = b"".join(len(s.encode()).to_bytes(4,"little")+s.encode() for s in ids)
    return 'b"' + ''.join(f'\\x{c:02x}' for c in data) + '"'


def selection(kind, row, lit):
    import json
    if kind == "inventory":
        s, pool, status, expected = row
        framed=expected.encode() if status else fields(json.loads(expected))
        n=len(framed)
        body=f"var native: FixedArray[u8,{max(1,n)}]=fixed_new()\n"
        if not status and n:
            body+=f"if at_available_rows(s: {lit(s)}, pool: {ids_literal(pool)}, edit d: native.as_mut_slice().tail_mut(1))!={(3<<32)+n}: return false\n"
        body+=f"if at_available_rows(s: {lit(s)}, pool: {ids_literal(pool)}, edit d: native.as_mut_slice())!={(status<<32)+n} or not native.as_slice().eq_at(0,{binary(framed)}): return false\n"
        return body+output(f"at_parse_available_simulators(s: {lit(s)}, pool: {ids_literal(pool)}",expected,lit,status)
    if kind == "sort":
        s,last,indices = row
        tag, message = 0, ""
        call = f"at_sort_candidates(s: {lit(s)}, last: {lit(last or '')}, present: {flag(last is not None)}, edit indices: ids.as_mut_slice())"
    else:
        s,query,installed,last,tag,indices,message = row
        call = f"at_select_simulator(s: {lit(s)}, query: {lit(query or '')}, ids: {ids_literal(installed)}, last: {lit(last or '')}, present: {flag(last is not None)}, edit indices: ids.as_mut_slice(), edit d: d.as_mut_slice())"
    body = f"var ids: FixedArray[u32,{max(1,len(json.loads(s)))}]=fixed_new()\n"
    if kind=="sort": query,installed=None,[]
    body += f"var d: FixedArray[u8,{max(1,len(message.encode()))}]=fixed_new()\n"
    body += f"let result_code={call}\n"
    checks = [f"result_code=={(tag<<32)+(len(message.encode()) if message else len(indices))}"]
    checks.extend(f"ids[{i}]=={idx}" for i,idx in enumerate(indices))
    if message:
        checks.append(f"d.as_slice().eq_at(0,{lit(message)})")
    body += "if not ("+" and ".join(checks)+"): return false\n"
    body += f"var native_ids: FixedArray[u32,{max(1,len(json.loads(s)))}]=fixed_new()\nvar native_d: FixedArray[u8,{max(1,len(message.encode()))}]=fixed_new()\n"
    body += f"let frame_code=at_rank_rows(s: {binary(fields(json.loads(s)))}, query: {lit(query or '')}, ids: {ids_literal(installed)}, last: {lit(last or '')}, present: {flag(last is not None)}, sort_only: {flag(kind=='sort')}, edit indices: native_ids.as_mut_slice(), edit d: native_d.as_mut_slice())\n"
    return body+"return "+" and ".join(checks).replace("result_code","frame_code").replace("ids[","native_ids[").replace("d.as_slice()","native_d.as_slice()")


def fields(rows):
    return b"".join(len(s).to_bytes(4,"little")+s for row in rows for s in
                    [row[key].encode() for key in ("udid","name","runtime","state","device_type")])


def binary(b):
    return 'b"'+''.join(f'\\x{c:02x}' for c in b)+'"'
