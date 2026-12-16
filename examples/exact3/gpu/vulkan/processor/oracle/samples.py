"""Project the complete synthetic record's whole cycle counts to GvSample."""
import json
from pathlib import Path
import shutil
import struct

import fault_run

def literal(data):
    return 'b"' + "".join("\\x%02x" % b for b in data) + '"'

def check(g, s):
    columns = []
    for line in (s/"trace").read_text().splitlines():
        case, data = line.split("\t")
        if case != "processor_tests::the_processor_s_rows_are_read_back_beside_the_rows_the_judge_reads":
            continue
        name, words, answer, status = json.loads(data)
        if name == "gv_processor_exact":
            assert status == 1 and len(words) == 100
            columns.append((words, answer[:4]))
    # Written, read and then read again with the held executors reversed.
    assert len(columns) == 12 and columns[:4] == columns[4:8] == columns[8:]
    csv = ["workload,block,elapsed,count,bytes"]
    body = Path("oracle/samples.lsrk").read_text()
    for key, (words, answer) in enumerate(columns[:4]):
        packed = bytearray()
        for i in range(24):
            present, cycles, ran, enabled = words[4+4*i:8+4*i]
            assert present and 0 < ran == enabled
            row = (key, i+1, ran, cycles, 0)
            csv.append(",".join(map(str,row)))
            packed.extend(struct.pack("<IIQQQ", *row))
        expected = literal(struct.pack("<4Q", *answer))
        body += f"""
pub fn test_gv_processor_samples_{key}() -> bool:
\treturn gv_processor_trace_column(data: {literal(packed)}, expected: {expected}, workload: {key})
"""
    fixed = Path("oracle/samples.csv")
    text = "\n".join(csv)+"\n"
    if g.mode == "record":
        fixed.write_text(text)
    assert fixed.read_text() == text
    shutil.copyfile("../shared.lsrk", s/"shared.lsrk")
    unit = s/"samples.lsrk"
    unit.write_text(body)
    report = json.loads(g.run([g.laser,"test",unit,"--json"], "samples"))
    assert report["passed"] == len(columns[:4])
    return dict(rows=len(csv)-1, tests=report["passed"], arms=report["arms"],
                sha256=fault_run.digest(fixed.read_bytes()))
