"""Check both execution and use of the return value at each adapter entry."""
import re, subprocess as sp
from pathlib import Path as P
import publish

# Expressions are the real pinned answers, including the two private
# predicates compiled against already-resolved plan fixtures.
ANSWERS = {
    'exact_stream_brotli_bytes': 'crate::sdui::stream::exact_stream_brotli_bytes()',
    'webview_bridge_brotli_bytes': 'crate::sdui::webview::webview_bridge_brotli_bytes()',
    'brotli_size': 'crate::sdui::brotli_size(source)',
    'emit_module_js': 'crate::sdui::emit_module_js(source)',
    'sha256_b64': 'crate::sdui::stream::sha256_b64(bytes)',
    'emit_streaming_document_head': 'crate::sdui::stream::emit_streaming_document_head(cfg)',
    'head_windows': 'crate::sdui::stream::emit_streaming_document_head(cfg)',
    'emit_deferred_slot_template': 'crate::sdui::stream::emit_deferred_slot_template(slot_id, inner_html)',
    'rewrite_dynamic_styles_to_cssom': 'crate::reference::rewrite_dynamic_styles_to_cssom(source)',
    'plan_uses_sdui': 'crate::plan_uses_sdui(plan)',
    'push_surface_attr': 'crate::push_surface_attr(plan, site, attrs)',
    'attach': 'crate::reference::attach(document_files, files)',
    'asset': 'crate::sdui::HOST_CORE_MJS.as_bytes().to_vec()',
    'limit': 'crate::sdui::CHUNK1_MAX_BROTLI',
}

def fault_bindings(source):
    # Change a successful result at the ABI, after executing the real K.
    # Keep data well formed so a panic cannot count as a detection.
    edits = {
        'web_exact_stream_brotli_bytes': 'out_ret = 0;',
        'web_webview_bridge_brotli_bytes': 'out_ret = 0;',
        'web_surfaces_brotli_size': 'out_ret = 0;',
        'web_surfaces_attach': 'heap[table[2] as usize] ^= 1;',
        'web_plan_uses_sdui': 'out_ret ^= 1;',
        'web_surfaces_limit': 'out_ret += 1;',
        'web_surfaces_head_step': 'if out_ret > 0 { dst[0] ^= 1; }',
    }
    for name in ('web_emit_module_js','web_sha256_b64','web_emit_streaming_document_head',
                 'web_emit_deferred_slot_template','web_rewrite_dynamic_styles_to_cssom',
                 'web_push_surface_attr','web_surfaces_asset'):
        edits[name]='dst[0] ^= 1;'
    for name,change in edits.items():
        start=source.index('pub fn '+name+'(')
        pos=source.index('    Ok(out_ret)',start)
        assert pos<source.index('\n}',start)
        source=source[:pos]+'    if crate::poison() { '+change+' }\n'+source[pos:]
    return source

def substitute(source,name):
    start=source.index('{',source.index('fn '+name+'('))+1
    end=source.index('\n}',start)
    # Preserve the caller's initial state for the reference. The original
    # adapter runs on a private copy for entries with mutable arguments.
    shadow={'attach':'let files=&mut files.clone();',
            'push_surface_attr':'let attrs=&mut attrs.clone();'}.get(name,'')
    result=source[source.index('fn '+name+'('):start-1].partition('->')[2].strip() or '()'
    body=source[start:end]
    return (source[:start]+'\n    if std::env::args().nth(1).as_deref()!=Some("skip") {\n'
            '        '+shadow+'\n        let _=std::hint::black_box((|| -> '+result+' {'+body+'\n        })());\n'
            '    }\n    '+ANSWERS[name]+source[end:])

def run(d,tree,libs,adapter):
    base=publish.reference(tree).replace('fn main(){plans();','fn fixed_vectors(){plans();')
    (d/'fault.rs').write_text(fault_bindings((d/'abi/surfaces.rs').read_text()))
    base+='\nmod surfaces { include!("fault.rs"); }\n'
    text='mod adapted {\n'+adapter+'\n}\nmod constants {\n'+P('oracle/adapter/constants.rs').read_text()+'\n}\n'
    text=text.replace('surfaces::','crate::surfaces::')
    # grow is the allocation helper used by the arithmetic boundary test.
    names=re.findall(r'^pub(?:\(crate\))? fn (\w+)\(',text,re.M)
    names.remove('grow')
    assert sorted(names)==sorted(ANSWERS),names
    probe=P('oracle/large.rs').read_text()+P('oracle/adapter/probe.rs').read_text()
    source=d/'probe_adapter.rs'
    exe=d/'probe_adapter'
    def build(name=None):
        content=text if not name else substitute(text,name)
        source.write_text(base+content+probe)
        sp.run(['rustc','--edition=2021','-Adead_code','-Aunused_variables',source,
                *libs,'-L',d,'-lstatic=surfaces','-o',exe],check=True)
    def check(cmd):
        seen=sp.check_output(cmd,text=True).splitlines()
        assert sorted(seen)==sorted(names),seen
        return seen
    build()
    passed=check([exe])
    check([exe,'fault'])
    size=int(sp.check_output([exe,'large']))
    assert size==1<<30
    refused={'skip':[], 'fault':[]}
    for name in names:
        build(name)
        check([exe])
        for mode in refused:
            result=sp.run([exe,mode],capture_output=True,text=True)
            assert result.returncode==1 and result.stderr.strip()=='unexpected result: '+name,(name,mode,result)
            refused[mode].append(name)
    return dict(command='rustc --edition=2021 probe_adapter.rs + ./probe_adapter [fault|skip|large]',
                entries=names,passed=len(passed),skips_refused=len(refused['skip']),
                rust_answers_refused=len(refused['fault']),publication_asset_bytes=size)
