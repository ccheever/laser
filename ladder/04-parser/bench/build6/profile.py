"""Instrument generated C in target/: inclusive lex/parse and print_dump residual.
Usage: python3 profile.py generated.c output-binary
"""
from pathlib import Path
import re
import subprocess
import sys

source, binary = map(Path, sys.argv[1:])
s = source.read_text()
wrappers = []
for name in ['lex', 'parse_fn', 'print_dump']:
    pattern = r'static ([^\n]+) f_'+name+r'\(([^;\n]*)\) \{'
    m = re.search(pattern, s)
    assert m, name
    result, params = m.groups()
    args = ', '.join(re.search(r'(\w+)$', p)[1] for p in params.split(','))
    s = s[:m.start()]+s[m.start():].replace(m[0], m[0].replace('f_'+name+'(', 'f_'+name+'_phase_impl('), 1)
    wrappers.append(f'''static {result} f_{name}({params}) {{
    double start = phase_now();
    {result} result = f_{name}_phase_impl({args});
    phase_{name} += phase_now() - start;
    return result;
}}''')
header = '''#include <time.h>
static double phase_lex, phase_parse_fn, phase_print_dump;
static double phase_now(void) {
    struct timespec t;
    clock_gettime(CLOCK_PROCESS_CPUTIME_ID, &t);
    return t.tv_sec + t.tv_nsec * 1e-9;
}
static void phase_report(void) {
    fprintf(stderr, "lex_ms=%.3f parse_ms=%.3f emit_residual_ms=%.3f\\n",
        phase_lex*1000, phase_parse_fn*1000, (phase_print_dump-phase_parse_fn)*1000);
}
'''
# Feature macros and stdio must precede the timing helper.
pos=s.index('/* A trap ends')
s=s[:pos]+header+s[pos:]
s += '\n'+'\n'.join(wrappers)+'\n'
s,n=re.subn(r'(int main\([^\n]*\) \{)',r'\1\natexit(phase_report);',s,count=1)
assert n == 1
patched = binary.with_suffix('.c')
patched.write_text(s)
subprocess.run(['cc','-O2','-std=c11','-ffp-contract=off','-g','-w',str(patched),'-lm','-o',str(binary)],check=True)
