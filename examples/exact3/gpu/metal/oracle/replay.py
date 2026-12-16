import struct
from pathlib import Path


def packed(values):
    return 'b"' + ''.join(f'\\x{b:02x}' for v in values for b in struct.pack("<Q", v)) + '"'


def cases(file):
    return [tuple(map(int, row.split())) for row in Path("oracle",file+".tsv").read_text().splitlines()]


def generate(target, focus):
    imports, body, counts = [], [], {}
    if focus in ("", "ticks"):
        rows = cases("ticks")
        imports.append('from "ticks.lsrk" import gm_convert_ticks')
        for i in range(0, len(rows), 16):
            body += [f"pub fn test_gm_ticks_{i}() -> bool:"]
            for a,b,c,d,e,f,ans in rows[i:i+16]:
                body += [f"\tif gm_convert_ticks(start: {a}, end: {b}, cpu0: {c}, gpu0: {d}, cpu1: {e}, gpu1: {f})!={ans}: return false"]
            body += ["\treturn true"]
        counts["ticks"] = len(rows)
    if focus in ("", "duration"):
        rows = cases("duration")
        imports.append('from "duration.lsrk" import gm_report_ns')
        for i in range(0,len(rows),24):
            body += [f"pub fn test_gm_duration_{i}() -> bool:"]
            for bits,ns in rows[i:i+24]:
                body += [f"\tif gm_report_ns({bits})!={ns}: return false"]
            body += ["\treturn true"]
        counts["duration"] = len(rows)
    if focus in ("", "feedback"):
        prelude = Path("oracle/feedback_replay.lsrk").read_text().splitlines()
        imports.append(prelude[0])
        body.extend(prelude[1:])
        count = 0
        traces = {}
        for line in Path("oracle/feedback.tsv").read_text().splitlines():
            if line.startswith("#"):
                current = traces[line[2:]] = []
            else:
                current.extend(map(int,line.split()))
                count += 1
        for name, trace in traces.items():
            body += [f"pub fn test_gm_{name}() -> bool:", "\tfacets fuel",
                     f"\treturn gm_trace({packed(trace)})"]
        counts.update(feedback_traces=len(traces),feedback_events=count)
    if focus in ("", "memory"):
        prelude = Path("oracle/memory_replay.lsrk").read_text().splitlines()
        imports.append(prelude[0])
        body.extend(prelude[1:])
        rows = cases("memory")
        for i,row in enumerate(rows):
            body += [f"pub fn test_gm_memory_{i}() -> bool:", "\tfacets fuel",
                     f"\treturn gm_memory_trace({packed(row)})"]
        counts["memory"] = len(rows)
    if focus in ("", "sampling"):
        prelude = Path("oracle/sampling_replay.lsrk").read_text().splitlines()
        imports.append(prelude[0])
        body.extend(prelude[1:])
        reuse = cases("reuse")
        body += ["pub fn test_gm_sample_reuse() -> bool:", "\tfacets fuel",
                 f"\treturn gm_reuse_trace({packed(x for row in reuse for x in row)})"]
        counts.update(pool_events=len(reuse),passes=0)
        for i,line in enumerate(Path("oracle/sampling.tsv").read_text().splitlines()):
            if line.startswith("error "):
                message = line[6:]
                body += ["pub fn test_gm_open() -> bool:", "\tfacets fuel",
                         "\tvar msg: FixedArray[u8, 64]=fixed_new()",
                         "\tif gm_timestamp_open(available: true, edit diagnostic: msg.as_mut_slice())!=0: return false",
                         f"\tif gm_timestamp_open(available: false, edit diagnostic: msg.as_mut_slice())!={len(message)}: return false",
                         f'\treturn msg.as_slice().eq_at(0, b"{message}")']
            else:
                row = list(map(int, line.split()[1:]))
                counts["passes"] += row[4]
                body += [f"pub fn test_gm_samples_{i}() -> bool:", "\tfacets fuel",
                         f"\treturn gm_sample_trace({packed(row)})"]
    if focus in ("", "counter"):
        prelude = Path("oracle/counter_replay.lsrk").read_text().splitlines()
        imports.append(prelude[0])
        body.extend(prelude[1:])
        rows = cases("counter")
        for i in range(0,len(rows),12):
            v = packed(x for row in rows[i:i+12] for x in row)
            body += [f"pub fn test_gm_counter_{i}() -> bool:", "\tfacets fuel",
                     f"\treturn gm_counter_trace({v})"]
        counts["counter"] = len(rows)
    if focus in ("", "probe"):
        prelude = Path("oracle/probe_replay.lsrk").read_text().splitlines()
        imports.append(prelude[0])
        body.extend(prelude[1:])
        rows = cases("probe")
        for i in range(0, len(rows), 10):
            body += [f"pub fn test_gm_probe_{i}() -> bool:", "\tfacets fuel"]
            for row in rows[i:i+10]:
                body += [f"\tif not gm_probe_trace({packed(row)}): return false"]
            body += ["\treturn true"]
        errors = cases("errors")
        def literal(bs):
            return 'b"' + ''.join(f'\\x{b:02x}' for b in bs) + '"'
        for i,(length, size, *bs) in enumerate(errors):
            assert length + size == len(bs)
            body += [f"pub fn test_gm_probe_message_{i}() -> bool:", "\tfacets fuel",
                     f"\treturn gm_probe_text(detail: {literal(bs[:length])}, expected: {literal(bs[length:])})"]
        counts.update(probe_traces=len(rows), probe_errors=len(errors))
    if focus in ("", "requests"):
        prelude = Path("oracle/request_replay.lsrk").read_text().splitlines()
        imports.append(prelude[0])
        body.extend(prelude[1:])
        rows = cases("requests")
        for i in range(0, len(rows), 10):
            body += [f"pub fn test_gm_requests_{i}() -> bool:", "\tfacets fuel"]
            for row in rows[i:i+10]:
                body += [f"\tif not gm_request_trace({packed(row)}): return false"]
            body += ["\treturn true"]
        counts["sdk_requests"] = len(rows)
    assert counts
    target.write_text("\n".join(imports + body) + "\n")
    return counts
