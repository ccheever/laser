"""Refuse changed provider and replay decisions on captured CLI inputs."""
import re
import shutil
import group_runner as g


def run(arguments=True,additional=()):
    work=g.work
    stage=work/'negative'
    stage.mkdir(exist_ok=True)
    for src in work.glob('*.lsrk'):
        if not src.name.endswith('_test.lsrk'):
            shutil.copyfile(src,stage/src.name)

    def verify(name,root,edits,keys):
        text=(work/(root+'_test.lsrk')).read_text()
        intro,*tests=text.split('pub fn test_cli_')
        picked=[]
        for key in keys:
            candidates=[s for s in tests if s.startswith(key+'_')]
            picked.append('pub fn test_cli_'+(candidates[0] if key=='tokens' else min(candidates,key=len)))
        text=intro+''.join(picked)
        for old,new in edits:
            assert text.count(old)==1,old
            text=text.replace(old,new)
        (stage/'bad_test.lsrk').write_text(text)
        result=g.run(2,'reject_'+name,[g.laser,'test','bad_test.lsrk'],cwd=stage,exits=(1,))
        failed=re.findall(r'FAIL test_cli_(\w+):',result)
        assert sorted([s.rsplit('_',1)[0] for s in failed])==sorted(keys),failed
        step=g.evidence['rungs']['2'][-1]
        step.update(negative=True,refused=failed,mutations=edits)
        assert step['passed']==0 and step['tests']==len(keys)

    for spec in additional:
        verify(*spec)

    if arguments:
        # Each changed helper is called only by its corresponding case.
        verify('arguments','boundary',[
            ('name.eq_at(0,b".")','name.eq_at(0,b"@")'),
            ('expected.eq_at(r.lo,part)','expected.eq_at(r.lo+1,part)'),
            ('return base_find(s: rendered,needle: c,start: as_u32(second)+b.len)>=0',
             'return base_find(s: rendered,needle: c,start: 0)<0'),
            ('cli_bake_resource_at(resources:,index: 1).value==two',
             'cli_bake_resource_at(resources:,index: 0).value==two'),
            ('if not cli_corpus_suffix(path: resolved,suffix: b".json"):',
             'if cli_corpus_suffix(path: resolved,suffix: b".json"):')],
            ['tree','repair','build','baked','static'])
    verify('lexer','tokens',[('if b==10:\n    rt.kind=CS_EOL',
                              'if b==10:\n    rt.kind=CS_ERROR')],['tokens'])
    # Change the output writer while leaving the decoder untouched.
    p=stage/'plan.lsrk'
    data=p.read_text()
    old='return plan_encode(header:, tables:, cells:, data:, spans: flat, text: text.as_slice(), bytes:, code:, edit dst:)'
    assert data.count(old)==1
    p.write_text(data.replace(old,'if not dst.push(0): return false\n\t'+old))
    verify('plan','round',[],['plan'])
    g.evidence['rungs']['2'][-1]['mutations']=[[old,'prepend one zero byte']]
