"""Verify the installed Rust bodies and observe actual native K entries.

The manifest is checked in, never derived from the installation under test.
A matching call count alone would allow a retained Rust body or an early
return before the call. Pin the reviewed text as well as the ordered calls.
"""
import hashlib
import json
import re
from pathlib import Path

CALL = re.compile(r'\bport_ffi::((?:co|st|fs)_\w+)\s*\(')

def verify(path, text, row):
    calls = CALL.findall(text)
    if calls != row['calls']:
        raise ValueError(f'{path}: expected K calls {row["calls"]}, installed {calls}')
    if hashlib.sha256(text.encode()).hexdigest() != row['sha256']:
        raise ValueError(f'{path}: installed body differs from reviewed overlay')

def check_overlay(package, original):
    manifest = json.loads(Path('oracle/adapter/entries.json').read_text())
    entries = set()
    omissions = 0
    for relative, row in manifest.items():
        text = (package/relative).read_text()
        verify(relative, text, row)
        entries.update(row['calls'])
        # Seed both the original-file fault and each single missing call in
        # memory. Never change the overlay or the real Rust reference here.
        source = original/relative
        if source.is_file():
            try:
                verify(relative, source.read_text(), row)
            except ValueError:
                pass
            else:
                raise AssertionError(f'{relative}: original Rust accepted')
        for match in CALL.finditer(text):
            try:
                verify(relative, text[:match.start()]+text[match.end():], row)
            except ValueError:
                omissions += 1
            else:
                raise AssertionError(f'{relative}: missing {match[1]} accepted')
    return sorted(entries), omissions

def instrument(s, entries, invoke):
    # Only the integration library is instrumented. Do not log in an
    # allocation-sensitive operation. Atomic flags survive worker threads.
    work = s/'observed'
    work.mkdir(exist_ok=True)
    code = (s/'abi/port.c').read_text()
    for i, name in enumerate(entries):
        signature = r'^uint32_t laser_'+name+r'\([^\n]*\) \{'
        code, count = re.subn(signature, lambda m: m[0]+f' observe_k({i});', code, flags=re.M)
        if count != 1:
            raise AssertionError(f'{name}: expected one K entry, found {count}')
    prefix = r"""
#include <stdatomic.h>
#include <stdio.h>
#include <stdlib.h>
static _Atomic unsigned char entered_k[ENTRY_COUNT];
static void observe_k(unsigned i) {
    if (!atomic_load_explicit(&entered_k[i], memory_order_relaxed))
        atomic_store_explicit(&entered_k[i], 1, memory_order_relaxed);
}
__attribute__((destructor)) static void save_entries(void) {
    const char *path = getenv("PORT_ENTRY_LOG");
    if (!path) return;
    char record[ENTRY_COUNT+1];
    for (unsigned i=0; i<ENTRY_COUNT; ++i)
        record[i] = '0' + atomic_load_explicit(&entered_k[i], memory_order_relaxed);
    record[ENTRY_COUNT] = 10;
    FILE *out = fopen(path, "ab");
    if (!out || fwrite(record, 1, sizeof record, out) != sizeof record || fclose(out)) abort();
}
""".replace('ENTRY_COUNT',str(len(entries)))
    (work/'port.c').write_text(prefix+code)
    invoke('clang','-O3','-std=c11','-ffp-contract=off','-I',s/'abi',
           '-c',work/'port.c','-o',work/'port.o')
    invoke('llvm-ar','rcs',s/'libport.a',work/'port.o')

def report(s, entries, omissions):
    records = (s/'entries.log').read_text().splitlines()
    if not records or not all(len(r)==len(entries) and set(r)<=set('01') for r in records):
        raise AssertionError('missing or incomplete K entry trace')
    seen = [name for i,name in enumerate(entries) if any(row[i]=='1' for row in records)]
    missing = sorted(set(entries)-set(seen))
    if missing:
        raise AssertionError(f'K entries absent from native tests: {missing}')
    return dict(checked_calls=omissions,entered=seen,unobserved=missing)
