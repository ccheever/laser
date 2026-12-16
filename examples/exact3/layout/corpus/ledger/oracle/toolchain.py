"""Match the oracle link to CARGO_PROFILE_RELEASE_LTO=false."""
import harness
from check import run

def invoke(*args, **kwargs):
    if args[0]=='rustc':
        args=tuple(a for a in args if a!='-Clto=thin')
    return run(*args, **kwargs)

harness.run=invoke
