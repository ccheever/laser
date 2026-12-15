"""For every regression, verify the actual test reaches and depends on K."""
import json

def audit(cargo,run,work,env):
    suite='grammar_and_recursion'
    log=cargo("integrated","test","--no-run","-p","exact-kernel-style",
              "--test",suite,"--message-format=json",env=env)
    events=[json.loads(line) for line in log.splitlines() if line.startswith('{')]
    exe,=[event['executable'] for event in events if event.get('executable')
          and event['target']['name']==suite]
    required={
        'aspect_ratio_numbers_follow_css_number_grammar':'ks_aspect_ratio_parse',
        'deeply_nested_accent_var_is_refused_without_recursing':'ks_role',
        'font_stretch_percentage_is_one_css_token':'ks_fx_value',
        'line_height_pixel_strings_use_css_numbers_and_case_insensitive_units':'ks_style_parse_pixel_length',
        'repeated_url_paints_are_refused_without_recursing':'ks_svg_paint',
        'safe_area_keeps_the_native_region_and_alignment_bits':'ks_generated_safe_area_bits',
    }
    trace=work/'trace_grammar'
    results={}
    for line in run(exe,'--list').splitlines():
        if not line.endswith(': test'):continue
        name=line.split(':')[0]
        skip=required[name]
        trace.write_text('')
        args=[exe,'--exact',name]
        positive=run(*args,env={'KS_TRACE_PATH':str(trace)})
        seen=set(trace.read_text().splitlines())
        assert skip in seen and 'test result: ok. 1 passed' in positive,(name,seen)
        if name.startswith('repeated_url_'):assert 'ks_clip_path_grammar' in seen
        trace.write_text('')
        refused=run(*args,env={'KS_TRACE_PATH':str(trace),'KS_SKIP_K':skip},rejected=True)
        assert skip in trace.read_text().splitlines() and '1 failed' in refused,(name,refused)
        results[name]={'bindings':sorted(seen),'skip_refused':skip}
    assert results.keys()==required.keys()
    return results
