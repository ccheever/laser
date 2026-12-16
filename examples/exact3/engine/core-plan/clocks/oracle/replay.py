from pathlib import Path


def source():
    files = ["vendor/base/006/fields.lsrk", "vendor/base/006/number.lsrk", "vendor/base/006/text.lsrk", "vendor/base/006/libm/integral.lsrk",
             "vendor/base/006/libm/remainder.lsrk", "vendor/num/records.lsrk", "vendor/num/writer.lsrk",
             "vendor/num/date.lsrk", "timers.lsrk", "format.lsrk", "live_time.lsrk"]
    import os
    return Path(os.environ.get("CP_SCHEMA","../types.lsrk")).read_text()+"\n".join(Path(f).read_text().replace('from "fields.lsrk" import base_Decimal, base_Width', "") for f in files)


def literal(h):
    if h == "-":
        return 'b""'
    return 'b"' + ''.join(f'\\x{v:02x}' for v in bytes.fromhex(h)) + '"'


def check(s):
    return f'\tif not ({s}): return false\n'


def func(name, body):
    return f'\npub fn test_cp_clocks_{name}() -> bool:\n\tfacets fuel\n' + body + '\treturn true\n'


def boolean(v):
    return ['false', 'true'][int(v)]


def replay(data, selected=None):
    rows = {}
    for line in data.splitlines():
        op, *args = line.split()
        if selected and op not in selected: continue
        rows.setdefault(op, []).append(args)
    tests = ''
    for op, cases in rows.items():
        if op == "stage":
            tests += stages(cases)
            continue
        for start in range(0, len(cases), 12):
            body = ''
            for args in cases[start:start+12]:
                if op == 'frame':
                    base, k, v = args
                    body += check(f'f64_to_bits(cp_clocks_virtual_frame(base: f64_from_bits({base}), k: {k}))=={v}')
                elif op == 'step':
                    flags, ms, live, now, cutoff, nominal, anchor, k, after, next_k, rearmed, done, final_ms = args
                    body += check(f'cp_clocks_fired(flags: {flags}, ms: {ms}, live: {boolean(live)}, now: {now}, cutoff: {cutoff}, nominal: {nominal}, anchor: {anchor}, k: {k}, after: {after}, next_k: {next_k}, rearmed: {rearmed}, done: {done}, final_ms: {final_ms})')
                elif op == 'format':
                    dt, now, off, fmt, text, reserve, delay, valid = args
                    body += check(f'cp_clocks_expect(dt: {dt}, now: {now}, off: {off}, name: b"{fmt}", text: {literal(text)}, reserve: {literal(reserve)}, delay: {delay}, valid: {boolean(valid)})')
                elif op == 'beat':
                    beat, interval, t, result = args
                    body += check(f'f64_to_bits(cp_clocks_beat_after(beat: f64_from_bits({beat}), interval: f64_from_bits({interval}), t: f64_from_bits({t})))=={result}')
                elif op == 'reschedule':
                    flags, ms, armed, rearmed, next_ms = args
                    body += check(f'cp_clocks_rescheduled(flags: {flags}, ms: {ms}, armed: {armed}, rearmed: {rearmed}, expected: {next_ms})')
                elif op == 'init':
                    flags, ms, interval, armed, next_ms, key = args
                    body += check(f'cp_clocks_initialized(flags: {flags}, ms: {ms}, interval: {interval}, armed: {armed}, expected: {next_ms}, keyed: {key})')
                elif op == 'due':
                    a,b,wa,wb,armed,index = args
                    body += check(f'cp_clocks_order(a: {a}, b: {b}, wa: {wa}, wb: {wb}, armed: {armed})=={index}')
                elif op == 'key':
                    tag, bits, present, payload = args
                    body += check(f'cp_clocks_keyed(tag: {tag}, bits: {bits}, present: {boolean(present)}, payload: {payload})')
                else:
                    raise ValueError(op)
            tests += func(op+str(start),body)
    return tests


def stages(cases):
    result = ""
    for i, (fresh, epoch, zone, shape, at, tag, dt, fmt, offset, changed, count, due, text, reserve, has) in enumerate(cases):
        if i==0 or fresh=="1":
            if i:
                result += func("stage"+str(i), body)
            body = """\tvar rows: FixedArray[u64, 14]=fixed_new()
\tvar bytes: FixedArray[u8, 320]=fixed_new()
\tvar effects: FixedArray[u64, 7]=fixed_new()
\tvar prev: FixedArray[u64, 4]=fixed_new()
\tvar meta: FixedArray[u64, 4]=fixed_new()
\tvar left: FixedArray[u8, 64]=fixed_new()
\tvar right: FixedArray[u8, 64]=fixed_new()
"""
        if tag=="retag":
            body += check('cp_live_times_write(edit rows: rows.as_mut_slice(), edit bytes: bytes.as_mut_slice(), id: 5, op: 0, present: true, bits: 0, text: b"span")==0')
            tag="time"
        for op, val in enumerate([tag, dt, fmt]):
            if val != '-':
                bits = val if op == 1 else '0'
                s = '' if op == 1 else val
                body += check(f'cp_live_times_write(edit rows: rows.as_mut_slice(), edit bytes: bytes.as_mut_slice(), id: 5, op: {op}, present: true, bits: {bits}, text: b"{s}")==0')
        body += check(f'cp_time_context(defaults: false, epoch: {epoch}, offset: {offset}, locale: b"en-US", zone: b"{zone}", edit meta: meta.as_mut_slice(), edit text: right.as_mut_slice())==0')
        contexts = 'a: prev.as_slice(), b: meta.as_slice(), left: left.as_slice().take(as_u32(prev[3])), right: right.as_slice().take(as_u32(meta[3]))'
        body += check(f'cp_live_times_stage_context(edit rows: rows.as_mut_slice(), edit bytes: bytes.as_mut_slice(), edit effects: effects.as_mut_slice(), at: f64_from_bits({at}), {contexts}, checked: true)==0')
        body += f'\tfor j{i} in 0..<4: prev[j{i}]=meta[j{i}]\n\tfor k{i} in 0..<64: left[k{i}]=right[k{i}]\n'
        body += check(f'cp_clocks_snapshot(rows: rows.as_slice(), bytes: bytes.as_slice(), effects: effects.as_slice(), changed: {boolean(changed)}, count: {count}, due: {0 if due=="-" else due}, has_due: {str(due!="-").lower()}, text: {literal(text)}, reserve: {literal(reserve)}, has_text: {boolean(has)})')
        if count!='0':
            body += check(f'rows[11]=={shape}')
    return result + func("stage_last", body)
