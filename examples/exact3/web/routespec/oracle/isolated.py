"""Isolate pure items for a short loop while the full private crate builds."""
from pathlib import Path
import os, subprocess, shutil

root=Path(os.environ['RUST_TREE'])
work=Path(os.environ['TMPDIR'])/'isolated'
work.mkdir(exist_ok=True)
web=root/'web/src'
def take(s,first,last):
    return s[s.index(first):s.index(last,s.index(first)+len(first))]
s=(web/'route_codec.rs').read_text()
t=(web/'route_codec_tests.rs').read_text()
(work/'codec_items.rs').write_text(take(s,'/// Declared parameter','    /// Build a codec')+
    take(s,'    pub(crate) fn param_names','pub(crate) fn plan_needs_encoder')+
    take(s,'impl GuardExpr {','/// Emit standalone guard')+
    take(s,'pub(crate) fn emit_codec','#[cfg(test)]').replace('super::ROUTE_ENCODER','ROUTE_ENCODER')+
    'const ROUTE_ENCODER:&str=include_str!("route-url-encode.js");\n'+take(t,'fn rich_codec_spec','fn eval_js_codec'))
u=(root/'location/src/url.rs').read_text()
(work/'url_items.rs').write_text(take(u,'pub fn canonical','/// The browser\'s `hash`')+take(u,'fn clean(','fn decode_bytes('))
for name,source,fn in [('escape','sanitize','escape_inline_script'),('quote','resource','quote')]:
    text=(web/(source+'.rs')).read_text()
    start=text.index('fn '+fn+'(')
    (work/(name+'.rs')).write_text('pub '+text[start:text.index('\n}', start)+2])
for p in ['route-url-input.js','route-url-encode.js']:
    shutil.copy(web/p,work)
for p in ['isolated.rs','adapter/rows.rs','adapter/spec.rs']:
    shutil.copy(Path('oracle')/p,work)
libs=sorted((Path(os.environ['CARGO_TARGET_DIR'])/'debug').rglob('*.rlib'))
args=['rustc','--edition=2021',str(work/'isolated.rs'),'-o',str(work/'harvest')]
for p in libs:
    args+=['-L',str(p.parent)]
    if p.name.startswith('libserde_json-'): args+=['--extern','serde_json='+str(p)]
subprocess.run(args,check=True)
(work/'vectors.bin').write_bytes(subprocess.check_output([work/'harvest']))
