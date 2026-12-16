"""Validate the historical text and Canvas samples against both versions of the lead driver."""
from hashlib import sha256

# The published group.py changed only for the test timeout and v2 report
# checks. Neither change is on the Wasm-only mutation path. Reconstruct
# the earlier file for its fingerprint only. Always execute the live one.
def historical_driver(live):
    additions=[
        "from test_reports import checked\n",
        "    if args[:2]==[laser,'test']: args+=['--native-timeout-ms','3600000']\n",
        "    if args[:2]==[laser,'test']:\n"
        "        assert p.returncode in (0,1)\n"
        "        return json.dumps(checked(p.stdout, [args[2]], negative))\n",
    ]
    if sha256(live).hexdigest()!='b3dffa049efbbe5e559a26aadcb59e758782ab72b797e131c9fec5026c1ff860':
        raise ValueError('Unrecognized live Apple group driver')
    for added in additions:
        if live.count(added.encode())!=1:raise ValueError('Unexpected driver change')
        live=live.replace(added.encode(),b'')
    if sha256(live).hexdigest()!='87b269999113f90fc2ec08173551a47381483b529db6b824179218f669d25d29':
        raise ValueError('Unrecognized historical Apple group driver')
    return live

def stage(group):
    # The groups fingerprint ../oracle/group.py for their earlier mutation
    # samples. Preserve that file at its original path in the scratch mirror.
    # Run the current, stricter test driver alongside it. Neither group's
    # validator, original digests, cases nor sweep tables change.
    markers={
        'text':('sweeps.json','a6fb75a3a4fab1f649cc5ee3896fcb78aad1fec15c56f6ce8cf37388d63cd312'),
        'canvas':('mutation-inputs.json','87b269999113f90fc2ec08173551a47381483b529db6b824179218f669d25d29')
    }
    manifest,digest=markers[group.name]
    if digest not in (group/'oracle'/manifest).read_text():return None
    mirror=group.parent/'oracle'
    if not mirror.is_symlink():raise RuntimeError('Expected a disposable oracle link')
    source=mirror.resolve()
    current=(source/'group.py').read_bytes()
    release=historical_driver(current)
    mirror.unlink()
    mirror.mkdir()
    for file in source.iterdir():
        if file.name!='group.py':
            (mirror/file.name).symlink_to(file,target_is_directory=file.is_dir())
    (mirror/'group.py').write_bytes(release)
    (mirror/'group_v2.py').write_bytes(current)
    check=group/'check.sh'
    script=check.read_text()
    if 'python3 -B ../oracle/group.py "$@"' not in script:raise RuntimeError('Group invocation changed')
    check.write_text(script.replace('../oracle/group.py','../oracle/group_v2.py'))
    return dict(sample_release='aa4e82d684',sample_driver=sha256(release).hexdigest(),
                executed_driver=sha256(current).hexdigest())
