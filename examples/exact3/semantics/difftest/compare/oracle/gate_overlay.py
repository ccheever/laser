"""Preserve original gate tests and the still-unported JSON reader and execution code."""
from pathlib import Path

def adapted(body):
    def remove(start,end):
        nonlocal body
        lo=body.index(start)
        hi=body.index(end,lo)
        body=body[:lo]+body[hi:]
    remove('use sha2::','use std::path')
    remove('/// The gate','const REFRESH:')
    remove('fn hash(', 'fn lines(')
    remove('fn check_checksum(', 'fn decode_record(')
    remove('fn verify_derivation(', '#[cfg(test)]')
    start='    let (derive, refresh) = match args'
    remove(start,'    let scripts = scripts()?;')
    body=body.replace('    let scripts = scripts()?;', '    let (derive, refresh) = mode(args)?;\n    let scripts = scripts()?;',1)
    remove('        let cases: Vec<_> = scripts','        if refresh {')
    body=body.replace('        if refresh {',
        '        let bytes = dt_encode(&scripts,&prepared,&observations,&digest)?;\n        if refresh {',1)
    original,tests=body.split('#[cfg(test)]',1)
    return (original.replace('PROGRAMS','programs()')+
            Path('compare/oracle/record_adapter.rs').read_text()+
            Path('compare/oracle/gate_adapter.rs').read_text()+'#[cfg(test)]'+tests)
