"""Generate native inputs and refuse early returns in every adapter entry."""
from pathlib import Path
import os
import re
from integration import adapter, w
from vectors import OPS


def compare(stage,run,args):
    env = dict(os.environ, WIDE_RS=str(Path("oracle/wide.rs").resolve()),TEXT_BINDINGS=str(w/'text.rs'),REPLACE_RS=str(w/'REPLACE_RS'), WRAP_RS=str(w/'WRAP_RS'),
               SANITIZE_CONSTANTS=str(w/'constants.rs'),
               SANITIZE_SCRIPT=str(Path('oracle/adapter/script.rs').resolve()))
    src = Path('oracle/compare.rs')
    driver = w/'compare'
    flags = [*args,'-L',w,'--extern','web_sanitize_k='+str(w/'libweb_sanitize_k.rlib')]
    run('rustc',src,*flags,'-o',driver,env=env)
    # Auditor A1 replaces the entire adapter body with the stock Rust implementation.
    pattern = r'(?ms)^pub fn escape_inline_style\(.*?^}'
    rust = (Path(env['RUST_TREE'])/'web/src/sanitize.rs').read_text()
    (w/'adapter.rs').write_text(re.sub(pattern,lambda _: re.search(pattern,rust)[0],adapter(),count=1))
    (w/'bypass.rs').write_text(src.read_text())
    run('rustc',w/'bypass.rs',*flags,'-o',w/'bypass',env=env)
    try:
        run(w/'bypass','256',env=env,reject=True,assertion=True)
    finally:
        stage['wide'] = int(run(driver,'wide'))
    count,bad,scalars = map(int, run(driver,'1000000').split())
    assert count>=1000000 and bad>0 and scalars>0
    stage['unicode'] = dict(scalars=scalars, properties=['is_control','is_whitespace'])
    stage['generated'] = dict(seed='0x119112101184',valid_per_entry=count,
                              entries=[name for name in OPS[:18] if name not in OPS[2:4]],
                              invalid_utf8_batches=bad)
    source = adapter()
    for name in OPS[:18]:
        at = source.index('{', source.index('fn '+name+'('))+1
        early = 'String::new()'
        if name.startswith('admit_'):
            early = 'Ok(())'
        if name in ['wrap_fragment_href','svg_local_ref','namespace_svg_def_id']:
            early = 'Ok(String::new())'
        if name=='allowed_schemes':
            early = 'Vec::new()'
        injection = f'\n    if std::env::var("SKIP_ENTRY").as_deref()==Ok("{name}") {{ return {early}; }}\n'
        source = source[:at]+injection+source[at:]
    (w/'adapter.rs').write_text(source)
    (w/'bypass.rs').write_text(src.read_text())
    run('rustc',w/'bypass.rs',*flags,'-o',w/'bypass',env=env)
    run(w/'bypass','256',env=dict(env,SKIP_ENTRY=''))
    refused = stage['skipped_adapter_refused'] = []
    for name in OPS[:18]:
        run(w/'bypass','256',env=dict(env,SKIP_ENTRY=name),reject=True,assertion=True)
        refused.append(name)
