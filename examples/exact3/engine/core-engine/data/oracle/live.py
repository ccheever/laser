"""Replay the input expressions from the original module test, preserving call order."""
from pathlib import Path
import re

def generate(package):
    src=(package/'tests/local_modules.rs').read_text()
    start=src.index('fn live_samples_commit')
    prefix=src[:start]
    tail=src[start:].replace('fn live_samples_commit','fn harvest_live_samples_commit')
    def record(m):
        seq,arg=m.groups()
        return f'''{{let verdict=engine.publish_module_value(cap, {seq}, {arg});
        println!("SAMPLE {{}} {seq} {{:?}} {{}}",cap.ticket(),verdict,engine.accepts_reply(cap));verdict}}'''
    tail,count=re.subn(r'engine.publish_module_value\(cap, (\d+), (Value::\w+\(.*?\))\)',record,tail)
    assert count>0
    (package/'tests/ce_data.rs').write_text(prefix+tail)
    return count
