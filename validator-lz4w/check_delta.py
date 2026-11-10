#!/usr/bin/env python3
"""Measured T1 composition: exact pins + literal binding + four-worker cached replay.
Usage, repository root: python3 validator-lz4w/check_delta.py TAG [PACKAGE]
The cache must first be populated by successful kernel checks with replay-cache.
This forces a re-check of the same image on showcase/checking/lz4-image.selection.
Its timing meets 60 s / 32 GB unofficially on shared Studio A under load,
without the heavy lock; the stage-3 record on a quiet machine is still owed.
The pin step cannot pass a new image: the pinned descriptors include literal
words, and check_image.py/check_port.py hard-code the image hash. A delta check
that a new image could pass is still owed to the merge-check pipeline.
"""
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
# @ref LLP 0010.002#3-stages — every T1 phase counts, including pins and literal binding.
tag = sys.argv[1]
package = sys.argv[2] if len(sys.argv) > 2 else 'validator-lz4w'
commands = [
    [sys.executable, 'validator-lz4w/check_port.py', '--package', package, '--tag', tag],
    [sys.executable, 'showcase/checking/replay-cache', tag, package, 'Lz4W.Headline',
     '-j', '4', '--memory-budget-gb', '32', '--invalidate', 'showcase/checking/lz4-image.selection',
     '--cache', 'raw/port1a/cache', '--output-root', 'raw/port1a/scheduler'],
]
for command in commands:
    subprocess.run(command, cwd=ROOT, check=True)
