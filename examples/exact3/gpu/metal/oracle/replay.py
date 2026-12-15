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
    assert counts
    target.write_text("\n".join(imports + body) + "\n")
    return counts
