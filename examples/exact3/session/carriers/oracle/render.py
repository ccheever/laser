"""Joined replay for the lead. Run with the group as cwd."""
from pathlib import Path
import runpy

def wake_tests(vectors):
    body = ["@export_abi","pub fn test_ses_carrier_wake() -> bool:"]
    for row in vectors.splitlines():
        s,op,a,b,r = row.split()
        body.append(f"\tif ses_carrier_wake(flags: {s}, op: {op}, signal: {a}, queued: {b})!={r}: return false")
    return "\n".join(body)+"\n\treturn true\n"

def replay():
    traces=runpy.run_path("oracle/generate.py")["trace_tests"]
    return (wake_tests(Path("oracle/wake.tsv").read_text())
            +traces(Path("oracle/trace.tsv").read_text())
            +Path("oracle/startup_tests.lsrk").read_text()
            +Path("oracle/factory_tests.lsrk").read_text()
            )
