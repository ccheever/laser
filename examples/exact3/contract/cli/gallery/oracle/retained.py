"""Validate the identity of a completed mutation sweep before reusing it."""
import csv
import json
import os
from group_runner import evidence, work, oracle, repo, audit
import samples


def checked_audit(module):
    cached=work/(module+'-audit.json')
    if cached.exists():
        old=json.loads(cached.read_text())
        if old['compiler_pin']!=evidence['compiler_pin']:
            cached.unlink()
    audit(module)
    data=evidence['rungs']['2'][-1]
    assert not data.get('current_inputs_sha256'), 'updated dependency needs a fresh mutation run'
