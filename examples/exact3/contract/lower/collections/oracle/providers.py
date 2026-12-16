"""Contract syntax and types for the cases that return before lowering."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

oracle = Path(__file__).resolve().parent
vendor = oracle/'vendor/contract'
syntax = vendor/'syntax'
services = syntax/'format/oracle/adapter'


def entries():
    # The unmodified cases use the normal (non-Slate) formatter path.
    fmt = (services/'fmt.rs').read_text()
    normal = fmt[:fmt.index('pub fn format_canonical')] + fmt[fmt.index('pub fn semantic_eq'):]
    names = set(re.findall(r'k::(cs_\w+)', normal)) - {'cs_fmt_diagnostic'}
    for part in ('refresh.inc','read.inc','window.inc'):
        names.update(re.findall(r'format_ffi::(ct_\w+)', (oracle/'adapter'/part).read_text()))
    names.update(re.findall(r'syntax_ffi::(cs_\w+)', (syntax/'cursor/oracle/statements.rs').read_text()))
    names.update(re.findall(r'syntax_ffi::(cs_\w+)', tokens()))
    names.update(re.findall(r'su::(cs_\w+)', (syntax/'substitute/oracle/adapter/wire.rs').read_text()))
    return sorted(names)


def source():
    # Mirror the syntax group's lex, tree and format join. Reuse the
    # lowerer's verified base files and include only one grammar table.
    base = oracle.parents[1]/'vendor/base'
    paths = [base/(s+'.lsrk') for s in ('fields','text','radix','number')]
    paths.append(syntax/'shared.lsrk')
    for group in ('lex','tree','format'):
        folder = syntax/group
        paths.extend(folder/name for name in (folder/'sources.txt').read_text().splitlines())
    parts = []
    for path in paths:
        body = path.read_text()
        if path == base/'fields.lsrk':
            body = body.replace('pub record ', 'record ')
        if path == base/'number.lsrk':
            first,body = body.split('\n',1)
            assert first == 'from "fields.lsrk" import base_Decimal, base_Width'
        parts.append(''.join(re.sub('^\t+',lambda m:'  '*len(m[0]),s)
                             for s in body.splitlines(keepends=True)).rstrip('\n')+'\n')
    parts.append((syntax/'cursor/cst_build.lsrk').read_text())
    block = (syntax/'cursor/blocks.lsrk').read_text()
    parts.append(block[block.index('fn cs_p_item_end('):].split('\n\n',1)[0]+'\n')
    for file in ('parser','names','statements'):
        parts.append((syntax/'cursor'/(file+'.lsrk')).read_text())
    for file in ('binds','walk'):
        parts.append((syntax/'walk'/(file+'.lsrk')).read_text())
    substitute = syntax/'substitute'
    for name in (substitute/'sources.txt').read_text().splitlines():
        parts.append((substitute/name).read_text())
    types = vendor/'types'
    parts.append((types/'algebra/support.lsrk').read_text())
    # Take complete exports verbatim. Later exports in statements need
    # the unrelated scheduling service, and resolution imports operands
    # only for diagnostics, outside the name dispatch function.
    for file,name in [('calls/statements','ct_calls_statement'),
                      ('shared/resolution','ct_resolve_name'),
                      ('collections/collection','ct_collections_window')]:
        text = (types/(file+'.lsrk')).read_text()
        at = text.index('@export_abi\npub fn '+name+'(')
        parts.append(text[at:].split('\n\n',1)[0]+'\n')
    joined = ''.join(parts).expandtabs(2)
    definitions = set(re.findall(r'^(?:pub )?(?:fn|record|sum) (\w+)',joined,re.M))
    calls = set(re.findall(r'\b((?:cs|ct)_\w+)\(',joined))
    assert not calls-definitions, calls-definitions
    return joined


def build(work):
    folder = work/'providers'
    folder.mkdir(exist_ok=True)
    code = source()
    (folder/'joined.lsrk').write_text(code)
    cmd = [os.environ['LASER'],'build','joined.lsrk','--release','--lean',
           '--target=native64','--emit-abi','abi','--static-lib','libfmt.a',
           '--symbol-prefix','clf_']
    result = subprocess.run(cmd, cwd=folder, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True)
    (folder/'build.log').write_text(result.stdout)
    if result.returncode:
        raise RuntimeError(result.stdout[-2000:])
    approved,total = map(int,re.search(r'(\d+)/(\d+) CheckIr sites approved by Lean',result.stdout).groups())
    data = dict(compiler=os.environ['K_PIN'],sha256=hashlib.sha256(code.encode()).hexdigest(),
                approved=approved,residual=total-approved,entries=entries())
    (work/'providers.json').write_text(json.dumps(data,indent=2)+'\n')
    print('pre-lowering services',data,flush=True)
    return folder


def tokens():
    text = (syntax/'cursor/oracle/nodes.rs').read_text()
    return text[:text.index('    #[inline(never)]\n    fn node_request')]


def statements(folder, src):
    # Replace just the statement driver and the same-component expansion.
    # Other parsing, normalization, lifting and substitution remain Rust.
    orig = Path(os.environ['RUST_TREE'])/'contract/syntax/src'
    parser = (orig/'parser.rs').read_text()
    i = parser.index('    pub(super) fn stmt(&mut self, action: Span)')
    j = parser.index('    // ---- view ',i)
    body = tokens()+(syntax/'cursor/oracle/statements.rs').read_text()
    (src/'parser.rs').write_text(parser[:i]+body.replace('syntax_ffi::','format_ffi::')+parser[j:])
    adapter = syntax/'substitute/oracle/adapter'
    subprocess.run([sys.executable,'-B',adapter/'codec.py'],cwd=folder,check=True)
    (src/'lib.rs').write_text((orig/'lib.rs').read_text()+'\nmod su_codec;\n')
    codec = (folder/'su_codec.rs').read_text().replace('su::cs_su_run','format_ffi::cs_su_run')
    (src/'su_codec.rs').write_text('#![allow(dead_code,unused_imports,missing_docs)]\n'+codec)
    calls = (orig/'inline/calls.rs').read_text()
    bridge = (adapter/'calls.rs').read_text()
    def expansion(text):
        start = text.index('pub fn expand_file(')
        return text[start:text.index('\n}',start)+2]
    # Returning the borrowed input is an ordinary no-op expansion. Use
    # that path for the bypass instead of retrying an empty arena.
    method = expansion(bridge).replace('let mut w = Input::new(13);',
        'if format_ffi::cl_skip("cs_su_run") {return (Cow::Borrowed(file), Vec::new())}\n'
        '    let mut w = crate::su_codec::Input::new(13);')
    (src/'inline/calls.rs').write_text(calls.replace(expansion(calls),method))


def install(work, overlay):
    from adapter.bypass import instrument
    folder = build(work)
    bindings = folder/'abi/joined.rs'
    instrument(bindings, entries(), 'clf_')
    bindings.write_text(bindings.read_text().replace('fn cl_skip(', 'pub fn cl_skip('))
    subprocess.run(['rustc','--edition=2024','--crate-name','format_ffi','--crate-type=rlib',
                    'abi/joined.rs','-O','-L','.','-l','static=fmt','-o','libformat_ffi.rlib'],
                   cwd=folder,check=True)
    # Use the formatter group's exact marshaller and driver in the disposable workspace.
    if not (folder/'work').exists():
        (folder/'work').symlink_to(overlay, target_is_directory=True)
    subprocess.run([sys.executable,'-B',services/'install.py'],cwd=folder,check=True)
    statements(folder,overlay/'contract/syntax/src')
    # Successful tokenization includes EOF. The CST includes a file root.
    # A default result with no entries must not reach the allocation retry.
    fmt = overlay/'contract/syntax/src/fmt.rs'
    code = fmt.read_text()
    for marker,check in [('raw.truncate(5*status.raw_count', 'status.count>0'),
                         ('nodes.truncate(c.value', 'c.value>0')]:
        assert code.count(marker)==1
        code = code.replace(marker, 'assert!('+check+');\n    '+marker)
    fmt.write_text(code)
    types = overlay/'contract/types/src'
    for file,start,end,part in [
        ('actions','                if served {','            }\n            Stmt::If {','refresh'),
        ('lib','                        if collections.reads.contains(span) {',
         '                    }\n                    if let Some(StatusRef::Write','read'),
        ('collections','pub(super) fn window_error(', 'impl Collections {\n    fn check_windows','window'),
    ]:
        path = types/(file+'.rs')
        text = path.read_text()
        i = text.index(start, text.index('Stmt::Refresh {') if file=='actions' else 0)
        j = text.index(end,i)
        path.write_text(text[:i]+(oracle/'adapter'/(part+'.inc')).read_text()+text[j:])


def replay(work):
    cases = (work/'syntax-cases').read_text()
    count = len(cases.splitlines())
    assert count and count == len((work/'inputs').read_text().splitlines())
    data = json.loads((work/'providers.json').read_text())
    data.update(cases=count, cases_sha256=hashlib.sha256(cases.encode()).hexdigest())
    (work/'providers.json').write_text(json.dumps(data,indent=2)+'\n')
    harness = (oracle/'harvest.rs').read_text()
    body = harness[harness.index('fn syntax_answer('):harness.index('fn tap(')]
    return '\n'+body+"""
#[test]
fn syntax_services() {
    let cases = &[
""" + cases + """    ];
    for (i, &(source, format, expected)) in cases.iter().enumerate() {
        assert_eq!(syntax_answer(source, format), expected, "case {i} {source:?}");
    }
}
"""


if __name__ == '__main__':
    build(Path(sys.argv[1]).resolve())
