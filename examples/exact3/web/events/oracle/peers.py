"""Resolve the lead's peers exactly once, including active's private plan decoder."""
from pathlib import Path
import re

def active(root):
    peer=root.parent/'active'
    return [peer/'vendor/plan'/(part+'.lsrk') for part in
            ('types','entry','reader','code/layout','code/decode')]+[peer/'walk.lsrk',peer/'auth.lsrk']

def shared(root):
    return [root.parent/'shared/adapter/plan_view.rs',root.parent/'shared/plan_view.lsrk',*active(root)]

def active_code(root):
    *paths,auth=active(root)
    # walk uses one private symbol from auth. Select it without pulling
    # the unrelated authentication implementation into the group binary.
    helper=re.search(r'(?m)^fn web_active_index\(.*(?:\n\t[^\n]*)+',auth.read_text())[0]
    return '\n'.join([helper]+[p.read_text() for p in paths])

def assemble(root,body):
    from census import join_sources
    return join_sources(active_code(root),
                        re.sub(r'(?m)^from "walk.lsrk" import .*$', '', body))+'\n'

def tested(result,path):
    assert result['ok'] and result['test_report_version']==2
    entry,=result['entries']
    assert Path(entry['path'])==path and entry['status']=='complete'
    assert all(t['status']=='passed' for t in entry['tests'])
    assert result['passed']==len(entry['tests'])
    # The root contains thousands of vector names. Keep evidence compact.
    result['entries']=[dict(path=path.name,status=entry['status'],tests=len(entry['tests']))]
    return result
