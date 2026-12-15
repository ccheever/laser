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


def bytecode_dependencies():
    # Same projection used in core-plan/bytecode/oracle/join.py. The base
    # comparator and plan code reader are already in this compilation.
    import re
    root=Path('vendor/engine/core-plan/bytecode/vendor')
    def project(path, names):
        blocks=re.split(r'(?=^(?:pub )?(?:fn|const|record) )',(root/path).read_text(),flags=re.M)
        return ''.join(next(block for block in blocks if re.match(
            r'(?:pub )?(?:fn|const|record) '+name+r'\b',block)) for name in names.split()).replace('@export_abi\n','')
    return (project('core-eval/strings.lsrk','CE_BAD CE_SPACE')+
        project('core-eval/wire.lsrk','CE_WIDTH ce_instruction')+
        project('plan/sources.lsrk','PLAN_RUNNER_OWNED_SOURCES plan_semantics_words plan_is_account_source plan_runner_owned_source plan_host_owned_source')+'\n')
