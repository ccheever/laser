"""Measure only the benchmark child, never the compiler or cargo processes."""
import resource, subprocess, sys
lines=subprocess.check_output(['./bench'],text=True).splitlines()
peak=resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
if sys.platform=='darwin':
    peak=(peak+1023)//1024
print(lines[0]+',paired_peak_kib')
for line in lines[1:]:
    print(f'{line},{peak}')
