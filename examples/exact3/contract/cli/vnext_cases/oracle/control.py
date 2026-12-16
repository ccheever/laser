from pathlib import Path
import subprocess as sp


def controls(work, laser, run, args, scanner):
    # A poisoned K scanner must be visible through the real adapter. A
    # skipped call or a discarded return makes Rust's original Ident win.
    change = '    rt.kind=CS_IDENT\n'
    assert change in scanner
    mutant = scanner.replace(change,'    rt.kind=CS_NUMBER\n',1)
    (work/'changed.lsrk').write_text(mutant)
    run(laser,'build','changed.lsrk','--release','--lean','--static-lib','libchanged.a',
        '--emit-abi','changed')
    body = Path('oracle/adapter/scan.rs').read_text()
    signature = 'pub fn scan_raw(src: &str) -> Vec<RawToken> {'
    assert body.count(signature) == 1
    original = 'contract_syntax::lex_raw::scan_raw(src)'
    versions = [body, signature+' '+original+' }',
                body.replace('pub fn scan_raw(', 'fn ignored(')+
                '\n'+signature+' let _ = ignored(src); '+original+' }']
    failed = []
    for i,version in enumerate(versions):
        src = ('use contract_syntax::lex_raw::{RawKind, RawToken};\n'
               'mod vnext_ffi {include!("changed/changed.rs");}\n'+version+
               '\nfn main() {assert_eq!(scan_raw("x")[0].kind, RawKind::Number);}\n')
        (work/'probe.rs').write_text(src)
        run('rustc','--edition=2024','probe.rs',*args,'-L','native=.','-lstatic=changed','-o','probe')
        p = sp.run([work/'probe'],cwd=work,capture_output=True,text=True)
        if i == 0:
            p.check_returncode()
        else:
            assert p.returncode and 'Ident' in p.stderr and 'Number' in p.stderr
            failed.append(['skipped','discarded'][i-1])
    return dict(entry='scan_raw',poison_reached=True,rejected=failed)
