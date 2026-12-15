"""Check every Rust test name and outcome against a build with no observer or adapter."""
from pathlib import Path
from collections import Counter
import re

def cases(log):
    entries=Counter()
    for line in log.splitlines():
        if line.startswith('test ') and ' ... ' in line:
            name,status=line[5:].split(' ... ',1)
            name=re.sub(r'\(line \d+\)','(line)',name)
            entries[(name,status)]+=1
    assert entries
    return entries

def verify(work,source,record):
    native=cases(source)
    integrated=cases((work/'integrated.log').read_text())
    assert native==integrated,(native-integrated,integrated-native)
    hits=set()
    for line in record.splitlines()[1:]:
        binary,name,entries=line.split('\t')
        if entries and name!='main': hits.add(name)
    missing=sorted(name for name,status in native if status=='ok' and name not in hits)
    return dict(passed=sum(n for (_,s),n in native.items() if s=='ok'),
                ignored=sum(n for (_,s),n in native.items() if s.startswith('ignored')),
                tests_without_K=missing)
