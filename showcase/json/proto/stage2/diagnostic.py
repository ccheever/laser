#!/usr/bin/env python3
"""[inferred] Remove only bounds/loop guards from a COPY under bench/raw.
Integer overflow, conversions, unwraps, grammar and exact refusals stay checked.
This output is diagnostic and must never be labelled the emitter ceiling.
"""
import pathlib,re,sys
source=pathlib.Path(sys.argv[1]).resolve()
assert '/showcase/json/bench/raw/' in str(source), source
text=source.read_text()
text,n=re.subn(r'if \(i >= len\) lsr_trap\("E_INDEX_OUT_OF_RANGE", "index out of range"\);', '',text)
assert n==1,n
text,n=re.subn(r'lsr_trap\("E_(?:INVARIANT|DECREASES)_FAILED", "specification clause failed"\);', '(void)0;',text)
assert n>0
source.write_text(text)
print(f'diagnostic: erased index guard and {n} loop guard failure sites; integer checks retained')
