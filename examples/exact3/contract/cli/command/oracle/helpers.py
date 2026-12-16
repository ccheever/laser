def stage(src,group,w,g):
    if group=='it/ahead':
        return src.replace('let ledger: Ledger', 'println!("toml\\t{}",crate::hex(&text)); let ledger: Ledger')
    src=src.replace('super::diagnostics::','diagnostics::')
    src=src.replace('../../../../apps/',str(g.rust/'apps')+'/')
    src=src.replace('std::process::Command::new(', 'diagnostics::Recorded::new(')
    tests=g.rust/'contract/cli/tests/it'
    h=(tests/'diagnostics.rs').read_text().split('fn same_error')[0]
    h=h[:h.index('#[test]')]+h[h.index('pub(super) struct App'):]
    h=h.replace('Command::new(', 'Recorded::new(')
    h=h.replace('let path = self.0.join(name);','crate::entry::written(name,source);let path = self.0.join(name);')
    h=h.replace('//!','//')
    process=(g.repo.parent/'diag_cases/oracle/process.rs').read_text().replace('struct Recorded','pub(super) struct Recorded').replace('    fn ','    pub(super) fn ')
    h+=process+'''
impl Recorded {
    pub(super) fn env(&mut self,k:&str,v:impl AsRef<std::ffi::OsStr>)->&mut Self {
        self.0.env(k,v);self
    }
}
'''
    return src+'\nmod diagnostics {\n'+h+'\n}\n'
