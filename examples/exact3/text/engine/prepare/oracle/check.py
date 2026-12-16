"""Use the engine harness, refreshing JS views after arena memory growth."""
import sys
from pathlib import Path

import section
from run import here, run


def group_run(*args, **kwargs):
    if args == ('node', here/'oracle/wasm.mjs'):
        return run('node', here/'prepare/oracle/wasm.mjs')
    return run(*args, **kwargs)


section.run = group_run
section.main('prepare', sys.argv[1] if sys.argv[1:] else 'full')
