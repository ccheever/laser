"""Exercise the command's u32 output counters without multi-GiB allocations."""
import os

predicate='w.n>4294967295 or ew.n>4294967295'

def check(root,work,run,report):
    src=(work/'tryout.lsrk').read_text()
    entry='pub fn cli_vocab_run('
    seed='var ew=cli_v_writer()'
    assert src.count(entry)==src.count(seed)==1
    src=src.replace(entry,entry+'before_out, before_err: u64, ')
    src=src.replace(seed,seed+'\n\tw.n=before_out\n\tew.n=before_err')
    tests=(root/'oracle/limits.lsrk').read_text()
    assert src.count(predicate)==2
    prefix,_,suffix=src.rpartition(predicate)
    for name,body in [('limits',src),('offset_fault',src.replace(predicate,'false',1)),
                      ('length_fault',prefix+'false'+suffix)]:
        path=name+'.lsrk'
        (work/path).write_text(body+'\n'+tests)
        run(2,os.environ['LASER'],'test',path,mutant=name!='limits')
    lines=(root/'vocab.lsrk').read_text().splitlines()
    report['offset_control']=dict(file='vocab.lsrk',line=str(next(i for i,s in enumerate(lines,1) if predicate in s)),
                                  was=predicate,became='false',refused_by='offset_fault.lsrk')
