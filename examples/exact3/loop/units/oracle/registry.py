"""Replay the unmodified integration test against the catalog adapter."""
import os
from pathlib import Path
import re


def compare(run,tree,dest,env):
    rel=Path('loop/tests/module_registry_selection.rs')
    assert (tree/rel).read_bytes()==(dest/rel).read_bytes()
    name='package_and_schema_changes_select_the_declaration_drift_check'
    cmd=['cargo','test','--offline','--locked','-p','exact-loop','--test',rel.stem,'--','--exact',name]
    output=run(cmd,cwd=dest,env=env)
    assert 'test '+name+' ... ok' in output
    binary=dest/re.search(r'Running tests/module_registry_selection.rs \((.+)\)',output)[1]
    refused=[]
    # The whole report runs in K; its one entry is the bypass that matters.
    for key in ('report',):
        result=run([binary,'--exact',name],cwd=dest,env=dict(env,LOOP_UNIT_BYPASS=key),reject=True)
        assert 'test '+name+' ... FAILED' in result and 'must select the registry declaration drift check' in result
        refused.append(key)
    return dict(command=' '.join(cmd),passed=1,cases=[name],bypass_rejected='report',bypasses_rejected=refused,
                bypass_command='LOOP_UNIT_BYPASS=$ENTRY module_registry_selection --exact '+name)
