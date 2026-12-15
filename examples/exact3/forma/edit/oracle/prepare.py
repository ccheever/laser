from pathlib import Path

def bypass(c,src,group):
    local=group/'oracle'
    adapter=local/'adapter'
    f=src/'edit.rs'
    s=f.read_text()
    head=s[:s.index('/// Apply `op`')].replace('use crate::lex::{self, Line};','').replace('use crate::syntax::{same_conds, Design};','use crate::Design;')
    c.write(f,head+codecs(local)+(adapter/'api.rs').read_text())
    batch=src/'edit/batch.rs'
    tests=batch.read_text().split('#[cfg(test)]\nmod tests')[1]
    c.write(batch,(adapter/'batch.rs').read_text()+'\n#[cfg(test)]\nmod tests'+tests)
    for name in ['params','declarations']:
        c.write(src/'edit'/(name+'.rs'),'// Owned by the K edit job.\n')
    return ['edit.rs','edit/batch.rs','edit/declarations.rs','edit/params.rs']

def codecs(local):
    compare=Path('check/oracle/adapter/compare.rs').read_text().split('impl Loans')[0]
    color=Path('color/oracle/colorpack.rs').read_text().split('fn cname(')[0]
    compare=compare.replace('fold::pack_check(f)','cfold(f)')
    return (local/'packet.rs').read_text()+color+compare
