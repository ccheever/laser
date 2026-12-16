"""Reuse a sample only for the same compiler and complete import closure."""
import json
import os
import shutil
from group_runner import audit, evidence, work, oracle
import samples


def checked_sample(module):
    meta = work/(module+'-audit.json')
    if meta.exists():
        prior = json.loads(meta.read_text())
        if prior.get('compiler_pin') != evidence['compiler_pin']:
            meta.unlink()
    # The common runner also supports replay-only reuse across builds.
    # Require its stronger full-input hash in this group.
    if meta.exists():
        prior.pop('replay', None)
        meta.write_text(json.dumps(prior))
    audit(module)
