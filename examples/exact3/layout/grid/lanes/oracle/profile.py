"""Interleave two lane_timing builds. Each fresh process reports in-process time."""
import csv
import subprocess
import sys

def measure(program):
    raw=subprocess.check_output([program,'lane-resume','sample-k'],text=True)
    elapsed,checksum=map(int,raw.split())
    assert elapsed>0
    return elapsed,checksum

def compare(normal,small):
    output=csv.writer(sys.stdout,lineterminator='\n')
    output.writerow(['pair','first','iterations','normal_ns','small_ns','control_ns','checksum'])
    for pair in range(1,32):
        first='normal' if pair%2 else 'small'
        arms=[normal,small] if pair%2 else [small,normal]
        a,b=map(measure,arms)
        control=measure(normal)
        assert a[1]==b[1]==control[1]
        n,s=(a,b) if pair%2 else (b,a)
        output.writerow([pair,first,640,n[0],s[0],control[0],n[1]])

if __name__=='__main__':
    compare(*sys.argv[1:])
