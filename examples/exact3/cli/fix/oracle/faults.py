from pathlib import Path

def mutations(run,body,tests):
    source=Path('fix/model.lsrk').read_text().rstrip()
    assert body.count(source)==1
    seeds=[
        ('component','if lo!=0 and i==lo+1','if lo==0 and i==lo+1',36),
        ('revision','if not xcli_f_equal(g:, a: g.read_u32_le(a+16)','if not xcli_f_equal(g:, a: g.read_u32_le(a+12)',36),
        ('count','w[tag]+=1','w[tag]+=2',37),
        ('spelling','w[at]=i','w[at]=0',36),
        ('applied','if g.read_u32_le(item+8)!=0: continue','if g.read_u32_le(item+8)==0: continue',36),
        ('summary','b" would apply, "','b" apply, "',37),
        ('reason','b"{\\x22detail\\x22:"','b"{\\x22info\\x22:"',37),
        ('dry run','if dry: xcli_p_b','if not dry: xcli_p_b',36),
    ]
    extra=[
        ('severity','if g.read_u32_le(r+8)!=0','if g.read_u32_le(r+8)==0',36),
        ('next applicability','if g.read_u32_le(a+4)!=g.read_u32_le(b+4): return false','if false: return false',38),
        ('next title','s: b": "','s: b":!"',38),
        ('original fix','if title and not xcli_f_equal','if false and not xcli_f_equal',40),
        ('stale','if not xcli_f_equal(g:, a: revision','if xcli_f_equal(g:, a: revision',41),
        ('producer','if id==1 and producer!=0','if id==1 and producer==0',41),
        ('invalid edits','b"the edits to "','b"the edit to "',37),
        ('old file','b"cannot replace "','b"replace "',37),
        ('unrepaired','b"The problem it reports remains."','b"The problem remains."',36),
        ('record fixes','if size==0:', 'if size<=2:',38),
    ]
    prefix='pub fn test_xcli_fix_'
    split=tests.split(prefix)
    labels=[]
    for name,before,after,index in seeds+extra:
        if name=='severity':
            source=Path('fix/findings.lsrk').read_text().rstrip()
            assert body.count(source)==1
        assert source.count(before)==1,(name,before)
        fault=body.replace(source,source.replace(before,after))
        assert run.replay(fault,split[0]+prefix+split[index+1],True)['failed']==1
        labels.append(name)
        print('Refused',name,flush=True)
    return labels
