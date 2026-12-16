"""Bind the separate generator sweep to the compiler and its complete inputs."""
import hashlib, json, os
from pathlib import Path
import schema_check

def inputs():
    paths=[Path('provider/order'),Path('provider/package.lsrk'),Path('provider/swift.lsrk'),
           Path('vendor/package.lsrk'),Path('../oracle/wasm.js'),Path('oracle/swift_test.lsrk'),
           Path('oracle/clipboard.swift.txt'),Path('oracle/schema.py'),Path('oracle/schema_check.py'),
           Path('oracle/workspace.py')]
    paths.extend(Path('vendor/schema')/name for name in Path('provider/order').read_text().splitlines())
    return dict(compiler=os.environ['K_PIN'],sources={str(path):hashlib.sha256(path.read_bytes()).hexdigest()
                                                    for path in paths})

def verified():
    path=Path('oracle/swift-mutations.json')
    cached=json.loads(path.read_text()) if path.exists() else {}
    graph=inputs()
    if graph==cached.get('inputs'):
        return schema_check.verified_sweep(cached['result'])
    result=schema_check.sweep()
    verified=schema_check.verified_sweep(result)
    path.write_text(json.dumps(dict(inputs=graph,result=result),indent=2)+'\n')
    return verified
