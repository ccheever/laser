"""Check the real Rust regression entry points in the installed overlay."""
import json


def audit(cargo,run,work,env):
    suite='grammar_and_recursion'
    log=cargo('integrated','test','--no-run','-p','exact-kernel-style',
              '--test',suite,'--message-format=json',env=env)
    events=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    exe,=[e['executable'] for e in events if e.get('executable') and e['target']['name']==suite]
    required={
        'aspect_ratio_numbers_follow_css_number_grammar':['ks_aspect_ratio_parse'],
        'deeply_nested_accent_var_is_refused_without_recursing':['ks_role'],
        'font_stretch_percentage_is_one_css_token':['ks_fx_value'],
        'line_height_pixel_strings_use_css_numbers_and_case_insensitive_units':['ks_rows_line'],
        'repeated_url_paints_are_refused_without_recursing':['ks_svg_paint','ks_clip_path_parse'],
        'safe_area_keeps_the_native_region_and_alignment_bits':['ks_generated_safe_area_bits'],
    }
    # The current clip owner calls the grammar inside K, after its link
    # guard. The Rust tracer sees the parse binding. Refuse skipping it too.
    body=(work/'style.lsrk').read_text().split('fn ks_clip_path_parse(',1)[1].split('\n@',1)[0]
    assert 'ks_clip_path_grammar(' in body
    trace=work/'trace_grammar'
    results={}
    for line in run(exe,'--list').splitlines():
        if not line.endswith(': test'):
            continue
        name=line.split(':')[0]
        trace.write_text('')
        args=[exe,'--exact',name]
        positive=run(*args,env={'KS_TRACE_PATH':str(trace)})
        seen=set(trace.read_text().splitlines())
        assert 'test result: ok. 1 passed' in positive,(name,seen)
        for key in required[name]:
            assert key in seen,(name,key,seen)
            trace.write_text('')
            refused=run(*args,env={'KS_TRACE_PATH':str(trace),'KS_SKIP_K':key},rejected=True)
            assert key in trace.read_text().splitlines() and '1 failed' in refused,(name,key,refused)
        results[name]=dict(bindings=sorted(seen),skip_refused=required[name][0],all_refused=required[name])
    assert results.keys()==required.keys()
    return results
