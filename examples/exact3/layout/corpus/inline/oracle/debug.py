"""Compare the unchanged debug controls, including assertions excluded in release."""
import re
from check import COMMANDS, OUT, RUST, run

def verify(env):
    filters=['controls::'+name+'::' for name in (
        'inline leading justify_spaces bidi_wrap bidi_pieces trailing_space '
        'vertical_align wrapping repairs paragraph_edges seeds paragraph_runs text_properties').split()]
    first=len(COMMANDS)
    result={}
    for label,root in [('stock',RUST),('adapter',OUT/'integrated')]:
        args=['--target-dir',OUT.parent/'layout-corpus-inline'/'stock-debug'] if label=='stock' else []
        code,log=run('cargo','test','--offline','--locked',*args,'-p','exact-layout-corpus',
            '--bin','exact-layout-corpus','--','--nocapture','--test-threads=1',*filters,
            cwd=root,env=env if label=='adapter' else {},failure=None)
        (OUT/(label+'-inline.log')).write_bytes(log)
        text=log.decode(errors='replace')
        counts=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
        if len(counts)!=1: raise RuntimeError(text[-2400:])
        passed,failed,ignored=map(int,counts[0])
        assert passed+failed+ignored>0 and 'lc_original_cases' not in text
        rows=[line for line in text.splitlines() if line.startswith(('not kept:','kept and gone:','nested ','paragraph-line-edges\tnested '))]
        names=re.findall(r'^    (controls::[a-z0-9_:]+)$',text,re.M)
        assert len(names)==failed and passed>0 and code==(101 if failed else 0)
        names.sort()
        result[label]=dict(exit=code,passed=passed,failed=failed,ignored=ignored,failures=names,diagnostic=rows)
        print('inline',label,passed,'passed',failed,'failed',ignored,'ignored',flush=True)
    assert result['stock']==result['adapter'], result
    result['refused_bypasses']=bypass(env)
    result['commands']=COMMANDS[first:]
    return result


def bypass(env):
    # Keep a single throwaway debug binary with one bypass active per run.
    # All four original tests must pass normally and fail on the bypass.
    root=OUT/'integrated'
    src=root/'layout/corpus/src/controls'
    check='controls::justify_spaces::justified_break_spaces_match_the_browser'
    trials=[
        ('lc_batch','cases','Vec::new()',check),
        ('lc_comparison','digest','String::new()',check),
        ('lc_comparison','compare','Vec::new()','controls::justify_spaces::seeded_rounding_the_line_once_is_refused'),
        ('lc_jobs','layout','Err(LayoutRefusal::Busy)','controls::paragraph_runs::intrinsic_widths_include_the_first_line_indent'),
    ]
    good=(OUT/'adapter-inline.log').read_text()
    originals={}
    outcomes={}
    try:
        for module,fn,value,name in trials:
            file=src/(module+'.rs')
            originals.setdefault(file,file.read_bytes())
            code=file.read_text()
            start=code.index('{',code.index('pub fn '+fn+'('))+1
            guard='\n    if std::env::var("LC_SKIP_CALL").as_deref()==Ok("'+fn+'"){return '+value+';}\n'
            file.write_text(code[:start]+guard+code[start:])
        for module,fn,value,name in trials:
            assert 'test '+name+' ... ok' in good,name
            code,log=run('cargo','test','--offline','--locked','-p','exact-layout-corpus','--bin','exact-layout-corpus',
                         name,'--','--exact','--test-threads=1',cwd=root,env={**env,'LC_SKIP_CALL':fn},failure=None)
            (OUT/('skip-'+fn+'.log')).write_bytes(log)
            assert code and b'0 passed; 1 failed' in log and ('test '+name+' ... FAILED').encode() in log,(name,log[-900:])
            outcomes[fn]=name
    finally:
        for file,original in originals.items(): file.write_bytes(original)
    return outcomes
