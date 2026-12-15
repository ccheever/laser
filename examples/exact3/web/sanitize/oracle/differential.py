"""Compare the adapter with Rust on generated inputs, and refuse adapters that skip K."""
from pathlib import Path
import json
import os
import re
from integration import adapter, w
from vectors import OPS

# What an adapter entry would return if Rust answered in place of K.
RUST = {
    'escape_inline_script': 'crate::rust::escape_inline_script(raw)',
    'escape_inline_style': 'crate::rust::escape_inline_style(raw)',
    'image_runtime_js': 'crate::rust::image_runtime_js()',
    'media_runtime_js': 'crate::rust::media_runtime_js()',
    'href_runtime_js': 'crate::rust::href_runtime_js(declared_custom_schemes)',
    'route_href_runtime_js': 'crate::rust::route_href_runtime_js(declared_custom_schemes)',
    'fragment_href_runtime_js': 'crate::rust::fragment_href_runtime_js(declared_custom_schemes)',
    'wrap_fragment_href': 'crate::wrap_fragment_href(source)',
    'admit_dynamic_svg_tag': 'crate::rust::admit_dynamic_svg_tag(tag, depth).map_err(|e| refusal(-4 - e as i64))',
    'namespace_svg_def_id': 'crate::rust::namespace_svg_def_id(sub_arena_id, raw_id).map_err(|e| refusal(-4 - e as i64))',
    'svg_local_ref': 'crate::rust::svg_local_ref(sub_arena_id, raw_id).map_err(|e| refusal(-4 - e as i64))',
    'admit_dynamic_svg_attr': 'crate::rust::admit_dynamic_svg_attr(attr, value).map_err(|e| refusal(-4 - e as i64))',
    'admit_dynamic_css_value': 'crate::rust::admit_dynamic_css_value(value).map_err(|e| refusal(-4 - e as i64))',
    'admit_mathml_tag_and_attr': 'crate::rust::admit_mathml_tag_and_attr(tag, attr).map_err(|e| refusal(-4 - e as i64))',
    'admit_url_scheme': 'crate::rust::admit_url_scheme(raw, sink, custom)',
    'allowed_schemes': 'crate::rust::allowed_schemes(sink, custom)',
    'allowed_schemes_pattern': 'crate::rust::allowed_schemes_pattern(sink, custom)',
    'runtime_safe_href_js': 'crate::rust::runtime_safe_href_js(custom)',
}


def early(name):
    if name.startswith('admit_'):
        return 'Ok(())'
    if name in ['wrap_fragment_href','svg_local_ref','namespace_svg_def_id']:
        return 'Ok(String::new())'
    if name=='allowed_schemes':
        return 'Vec::new()'
    return 'String::new()'


def compare(stage,run,args):
    env = dict(os.environ, WIDE_RS=str(Path('oracle/wide.rs').resolve()),TEXT_BINDINGS=str(w/'text.rs'),
               REPLACE_RS=str(w/'REPLACE_RS'), WRAP_RS=str(w/'WRAP_RS'),
               SANITIZE_CONSTANTS=str(w/'constants.rs'),
               SANITIZE_SCRIPT=str(Path('oracle/adapter/script.rs').resolve()))
    src = Path('oracle/compare.rs')
    driver = w/'compare'
    # The poisoned bindings fail every K call while their flag is set.
    flags = [*args,'-L',w,'--extern','web_sanitize_k='+str(w/'poison'/'libweb_sanitize_k.rlib')]
    run('rustc',src,*flags,'-o',driver,env=env)
    assert set(RUST)==set(OPS[:18])

    def bypass(source, label):
        (w/'adapter.rs').write_text(source)
        (w/'bypass.rs').write_text(src.read_text())
        run('rustc',w/'bypass.rs',*flags,'-o',w/'bypass',env=env)
        return label

    # Auditor seed A1: the stock Rust body of escape_inline_style pasted into the adapter.
    pattern = r'(?ms)^pub fn escape_inline_style\(.*?^}'
    rust = (Path(env['RUST_TREE'])/'web/src/sanitize.rs').read_text()
    bypass(re.sub(pattern,lambda _: re.search(pattern,rust)[0],adapter(),count=1),'A1')
    run(w/'bypass','256',env=env,reject=True,assertion=True)
    stage['auditor_a1_refused'] = True

    # Every entry, made to return early or to return the Rust answer.
    source = adapter()
    for name in OPS[:18]:
        at = source.index('{', source.index('fn '+name+'('))+1
        injection = (f'\n    if std::env::var("SKIP_ENTRY").as_deref()==Ok("{name}") {{ return {early(name)}; }}'
                     f'\n    if std::env::var("RUST_ENTRY").as_deref()==Ok("{name}") {{ return {RUST[name]}; }}\n')
        source = source[:at]+injection+source[at:]
    bypass(source,'entries')
    run(w/'bypass','256',env=dict(env,SKIP_ENTRY='',RUST_ENTRY=''))
    skipped = stage['skipped_adapter_refused'] = []
    answered = stage['rust_answer_refused'] = []
    for name in OPS[:18]:
        run(w/'bypass','256',env=dict(env,SKIP_ENTRY=name),reject=True,assertion=True)
        skipped.append(name)
        run(w/'bypass','256',env=dict(env,RUST_ENTRY=name),reject=True,assertion=True)
        answered.append(name)

    count,bad,scalars,poisoned = map(int, run(driver,'1000000').split())
    assert count>=1000000 and bad>0 and scalars>0 and poisoned==18*((count+15)//16)
    stage['unicode'] = dict(scalars=scalars, properties=['is_control','is_whitespace'])
    stage['generated'] = dict(seed='0x119112101184',valid_per_entry=count,
                              entries=[name for name in OPS[:18] if name not in OPS[2:4]],
                              part_sizes=[32,33,38,47,64],
                              invalid_utf8_batches=bad, poisoned_calls_refused=poisoned)
    wide = stage['wide'] = json.loads(run(driver,'wide'))
    assert wide['bytes']>2**32 and len(wide['equal'])==14
