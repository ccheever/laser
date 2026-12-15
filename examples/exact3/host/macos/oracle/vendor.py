from pathlib import Path

WEBVIEW = Path('vendor/modules/packages/webview/artifact_jail.lsrk')


def policy():
    # Only these two literal declarations are referenced by the Mac host.
    constants=[line for line in WEBVIEW.read_text().splitlines()
               if line.startswith(('const WV_CSP:', 'const WV_RULE:'))]
    assert len(constants)==2
    return '\n'.join(constants)+'\n'


def verify_dependencies():
    for p in Path('vendor').rglob('*.lsrk'):
        rel=p.relative_to('vendor')
        if rel.parts[0]=='base':
            continue
        if p.read_bytes() != (Path('../..')/rel).read_bytes():
            raise ValueError('stale dependency '+str(p))
