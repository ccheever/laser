#!/usr/bin/env python3
"""Keep the generated Caltrain fixture's nested build offline and locked."""
import os
import shutil
import sys
from pathlib import Path

args = sys.argv[1:]
if args[:1] == ['build']:
    # stage_drawer creates a fresh, dependency-free workspace on each run.
    # Include its sole package in Cargo.lock before invoking cargo --locked.
    assert Path.cwd().is_relative_to(Path(os.environ['TMPDIR']).resolve())
    assert 'name = "caltrain-map"' in Path('Cargo.toml').read_text()
    lock = Path('Cargo.lock')
    if not lock.exists():
        lock.write_text('version = 4\n\n[[package]]\nname = "caltrain-map"\nversion = "0.0.0"\n')
    cargo = shutil.which('cargo')
    os.execv(cargo, [cargo, 'build', '--offline', '--locked', *args[1:]])

# Cargo passes the rustc executable as the first RUSTC_WRAPPER argument.
# Only the Caltrain test uses env!("CARGO") to build a temporary crate.
if 'caltrain_home' in args and '--test' in args:
    os.environ['CARGO'] = str(Path(__file__).resolve())
if os.environ.get('NODES_PREVIOUS_RUSTC_WRAPPER'):
    args.insert(0, os.environ['NODES_PREVIOUS_RUSTC_WRAPPER'])
os.execvp(args[0], args)
