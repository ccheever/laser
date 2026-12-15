"""Resolve build artifacts from this Cargo invocation on either host."""
import json

def artifacts(log):
    for line in log.splitlines():
        if line.startswith('{'):
            row=json.loads(line)
            if row.get('reason')=='compiler-artifact':
                yield row

def executable(log,name):
    paths={row['executable'] for row in artifacts(log)
           if row.get('executable') and row['target']['name']==name}
    assert len(paths)==1,(name,paths)
    return paths.pop()
