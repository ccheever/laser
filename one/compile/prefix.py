"""WITHDRAWN: missing negative include lookups can reuse a stale AST.

Research reproduction only. No ordinary build imports this module.

@ref LLP 0068.032.000#trial — retain optimized flags, checks and exact object bytes.
"""
import hashlib
import json
import os
import re
import shlex
import subprocess as sp
import tempfile
from pathlib import Path


def fingerprint(path):
    p = Path(path)
    s = p.stat()
    return [str(p), s.st_size, s.st_mtime_ns, hashlib.sha256(p.read_bytes()).hexdigest()]


def command(cmd):
    """Use a cached AST only for a generated non-main native unit's initial directives."""
    from disk import cache, keep, was_kept
    from units import compiler, headers
    if '-c' not in cmd or not str(cmd[-1]).endswith('.c'):
        return cmd
    c = Path(cmd[-1])
    text = c.read_text()
    match = re.match(r'(#define UNIT [1-9]\d*u\n(?:#[^\n]*\n)+)', text)
    if not match or '#include "rt.h"' not in match[1]:
        return cmd
    prefix = match[1]
    # The cache key includes contents even when size and timestamp were preserved.
    clang, mark, sdk = compiler()
    flags = list(cmd[1:cmd.index('-c')])
    key = hashlib.sha256(repr((mark, sdk, flags, prefix)).encode() + headers()).hexdigest()[:40]
    head, pch, manifest = [cache() / (key + suffix) for suffix in ('.prefix.h', '.pch', '.deps.json')]
    valid = False
    try:
        deps = json.loads(was_kept(manifest) or b'null')
        valid = pch.is_file() and head.read_text() == prefix and deps and all(fingerprint(d[0]) == d for d in deps)
    except (OSError, ValueError, TypeError):
        pass
    if not valid:
        keep(head, prefix.encode())
        if not head.exists():
            return cmd
        with tempfile.TemporaryDirectory() as tmp:
            made, dep = Path(tmp) / 'prefix.pch', Path(tmp) / 'prefix.d'
            done = sp.run([clang, *flags, '-x', 'c-header', str(head), '-MD', '-MF', str(dep), '-o', str(made)], capture_output=True, text=True)
            if done.returncode:
                return cmd
            dependencies = shlex.split(dep.read_text().replace('\\\n', '').partition(':')[2])
            try:
                checks = [fingerprint(p) for p in dependencies]
            except OSError:
                return cmd
            keep(pch, made.read_bytes())
            keep(manifest, json.dumps(checks).encode())
    if not pch.exists():
        return cmd
    # Pin the cached file for this compile if another request evicts the cache.
    from disk import have
    local = c.with_suffix('.pch')
    if not have(pch, local):
        return cmd
    c.write_text(text[len(prefix):])
    return [*cmd[:-1], '-include-pch', str(local), str(c)]
