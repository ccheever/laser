from pathlib import Path


def source():
    files = ["vendor/base/004/text.lsrk", "vendor/base/libm/integral.lsrk",
             "vendor/base/libm/remainder.lsrk", "vendor/num/records.lsrk", "vendor/num/writer.lsrk",
             "vendor/num/date.lsrk", "timers.lsrk", "format.lsrk", "live_time.lsrk"]
    return "\n".join(Path(f).read_text() for f in files)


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
