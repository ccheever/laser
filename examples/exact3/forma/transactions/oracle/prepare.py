from pathlib import Path
import re

folder=Path("transactions/oracle")
def packet():
    data=Path("check/oracle/design.rs").read_text()
    data=data[:data.index("pub(crate) fn design")]+"""fn append(s:&mut Tape,base:usize,d:&Design,v:&Vocab){
    s.text(base,&d.name);
"""+data[data.index('    s.list(4,'):data.index('    s.0\n}')]
    return re.sub(r's\.(list|strings)\((\d+),',r's.\1(base+\2,',data)+"""
}
pub(crate) fn versions(a:&Design,b:&Design,c:&Design)->Vec<u8>{
    let mut s=Tape(vec![0;144]);
    for (i,d) in [a,b,c].iter().enumerate(){ append(&mut s,i*48,d,&Vocab::default()) }
    s.0
}
"""+(folder/"packet.rs").read_text()+Path("check/oracle/adapter/compare.rs").read_text().split("impl Loans")[0]

def prepare(c,stock):
    exe=c.work/'string-debug'
    c.run('rustc','--edition=2021',folder/'debug.rs','-o',exe)
    table,count=c.run(exe).splitlines()
    assert int(count)==0x110000-0x800
    assert table.strip()==Path("transactions/debug.lsrk").read_text().splitlines()[0]
    c.stage['debug_scalars']=int(count)

def instrument(c,dst,example):
    c.write(dst/'txn.rs',packet())
    c.write(dst/'mock.rs',(folder/'mock.rs').read_text())
    f=dst/'file.rs'
    c.write(f,f.read_text().replace('std::fs::','crate::mock::').replace('use std::io::Write;',''))
    f=dst/'fold.rs'
    c.write(f,f.read_text()+'\n'+Path("color/oracle/colorpack.rs").read_text().replace('fn cfold(', 'pub(crate) fn pack_check(').split('fn cname(')[0])
    f=dst/'session.rs'
    c.write(f,re.sub(r'(?m)^fn (shape|changed_tokens|foldable)\(',r'pub(crate) fn \1(',f.read_text()))
    f=dst/'history.rs'
    code,tests=f.read_text().split('#[cfg(test)]',1)
    calls=re.findall(r'#\[test\]\s+fn (\w+)\(\)',tests)
    assert len(calls)==10
    tests=tests.replace('mod tests {','pub(crate) mod tests {\nuse crate::samples::{edits,revert};\npub(crate) fn run(){'+''.join(case+'();' for case in calls)+'}').replace('#[test]','')
    c.write(f,code+tests)
    return example.replace('mod samples {','mod mock;mod txn;\nmod samples {')

def bypass(c,src,group):
    lib=src/'lib.rs'
    c.write(lib,lib.read_text()+'\nmod txn;\n')
    c.write(src/'txn.rs',packet())
    f=src/'history.rs'
    data=f.read_text()
    code=data[:data.index('use crate::edit')]+"""use crate::{Op,Design};
"""+data[data.index('/// What an edit'):data.index('impl What {')]
    code+=data[data.index('/// One edit between'):data.index('/// The edits from')]
    code+=data[data.index('/// Why one edit'):data.index('/// The inverse of the commit')]
    code+=(group/'oracle/adapter/history.rs').read_text()
    c.write(f,code+'\n'+data[data.index('#[cfg(test)]'):])
    f=src/'file.rs'
    data=f.read_text()
    code=data[:data.index('impl FileEdit {')]+data[data.index('/// A file, design'):data.index('/// Read and check')]
    c.write(f,code+(group/'oracle/adapter/file.rs').read_text())
    f=src/'session.rs'
    data=f.read_text()
    code=data[:data.index('impl Class {')]+data[data.index('/// A transaction planned'):data.index('impl Default for Synthetic')]+data[data.index("/// D7's retention"):data.index('impl Retention {')]
    code+=data[data.index('/// A refusal: the file'):data.index('/// Plan `ops`')]
    c.write(f,code+(group/'oracle/adapter/session.rs').read_text())
    return ['history.rs','file.rs','session.rs']

def stress(c,stock):
    import os, subprocess, tempfile
    target=c.work/'integrated'
    src=(folder/'stress.rs').read_text()
    args=('-p','exact-forma','--example','transaction_audit')
    def build(root):
        c.write(root/'forma/examples/transaction_audit.rs',src)
        env={'FORMA_ABI':str(c.abi)} if root==target else {}
        c.cargo(root,'build',*args,env=env)
        base=c.target_dir/'integrated' if root==target else c.target_dir
        exe=base/'release/examples/transaction_audit'
        assert exe.is_file()
        return exe
    def observe(exe,short=False,skip=''):
        # Every binary runs in a new empty scratch directory, including
        # mutants which may leave a file behind on a panic.
        env=dict(os.environ,FORMA_SKIP=skip)
        if short: env['FORMA_BRIEF_SAMPLE']='1'
        else: env.pop('FORMA_BRIEF_SAMPLE',None)
        with tempfile.TemporaryDirectory(dir=c.work) as root:
            p=subprocess.run([exe],cwd=root,env=env,timeout=90,capture_output=True,text=True)
        if p.returncode:
            assert skip and 'panicked at' in p.stderr,(skip,p.stderr[:800])
            return None
        return p.stdout.splitlines()
    baseline=observe(build(stock))
    after=observe(build(target))
    assert len(baseline)==len(after),(len(baseline),len(after))
    for i,(a,b) in enumerate(zip(baseline,after)):
        assert a==b,(i,a,b)
    traces={key:sum(x.startswith(key+' ') for x in baseline) for key in ['history','plan','undo','profile','write','symlink','concurrent','exclusive']}
    assert traces['history']==1000 and traces['plan']==60 and traces['undo']>0
    if os.name=='posix':assert traces['symlink']==1
    c.stage['transaction_traces']=traces
    # Detour one generated binding at a time, after the unmodified tests.
    # A default result from a skipped request must be observable.
    bindings=target/'laser-forma/src/lib.rs'
    original=bindings.read_text()
    changed=original
    names=[]
    for p in sorted(folder.parent.glob('*.lsrk')):
        for fn in re.findall(r'(?m)^pub fn (\w+)\(',p.read_text()):
            names.append(fn)
            hook='    if std::env::var("FORMA_SKIP").as_deref()==Ok("'+fn+'"){return Ok(Default::default())}\n'
            changed,n=re.subn(r'(?m)^pub fn '+fn+r'\(.*\{\n',lambda m:m[0]+hook,changed)
            assert n==1,fn
    c.write(bindings,changed)
    try:
        exe=build(target)
        control=observe(exe,True)
        assert control==baseline[:len(control)] and control[-1].startswith('history 1 ')
        detected={}
        for fn in names:
            output=observe(exe,True,fn)
            assert control!=output,fn
            detected[fn]='panic' if output is None else 'output'
        c.stage['skipped_bindings']=detected
    finally:
        c.write(bindings,original)
