"""Count malloc/realloc calls in the generated microbenchmark, separately from timing.
Usage: python3 alloc.py generated.c output-binary
"""
from pathlib import Path
import subprocess
import sys

source, binary = map(Path, sys.argv[1:])
s = source.read_text()
pos = s.index('/* A trap ends')
s = s[:pos] + '''static unsigned long long bench_allocs, bench_grows;
static void bench_report(void) {
    fprintf(stderr, "malloc=%llu realloc=%llu\\n", bench_allocs, bench_grows);
}
''' + s[pos:]
s = s.replace('void *p = malloc(n ? n : 1);', 'bench_allocs++; void *p = malloc(n ? n : 1);')
s = s.replace('p = realloc(p, (size_t)next * elem);', 'bench_grows++; p = realloc(p, (size_t)next * elem);')
s = s.replace('int main(void) {', 'int main(void) {\natexit(bench_report);')
patched = binary.with_suffix('.c')
patched.write_text(s)
subprocess.run(['cc', '-std=c11', '-O2', '-g', '-w', str(patched), '-lm', '-o', str(binary)], check=True)
for mode in ['push', 'extend', 'concat']:
    import os
    r = subprocess.run([str(binary)], env=dict(os.environ, MODE=mode), capture_output=True, check=True)
    print(mode, r.stderr.decode().strip())
