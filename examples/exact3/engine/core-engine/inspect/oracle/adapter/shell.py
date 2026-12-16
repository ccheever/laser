"""Install the lead's singleton shell handles at the scratch engine's transitions."""
from workspace import pkg, write

loans="""
    pub(super) fn inspect_pairs(&self)->impl Iterator<Item=(u32,u32)> + '_ {
        self.core_to_kernel.iter().map(|(&n,&v)|(n,v))
    }
    pub(super) fn inspect_tokens(&self)->impl Iterator<Item=(u32,&str,&str)> + '_ {
        self.tokens.iter().map(|(&(view,row),(_,text))|(view,row.name(),text.as_str()))
    }
"""

def shell(rust,tree):
    for name in ['lib.rs','terminal_reload.rs','style_snapshot/mod.rs']:
        path=pkg/'src'/name
        code=(rust/path).read_text()
        def edit(old,new):
            nonlocal code
            assert code.count(old)==1,old
            code=code.replace(old,new)
        if name=='lib.rs':
            edit('    retired: bool,','    shell: inspect_k::CeEngine,')
            edit('            retired: false,','''            shell: inspect_k::ce_shell_new(
                id,1,1,1,1,u32::from(cfg!(exact_back_fence_active)),
                u32::from(cfg!(not(exact_core_no_std))),u32::from(reply_epoch.is_some()),
                1,1,1,1,1,u32::from(cfg!(not(exact_core_no_std))),
                u32::from(cfg!(all(feature="app-modules",not(exact_core_no_std)))),
                u32::from(cfg!(not(exact_core_no_std)))).unwrap(),''')
            edit('if self.retired {','if self.shell.retired!=0 {')
            edit('self.retired = true;\n        if self.session.is_some() {','if inspect_k::ce_shell_retire(&mut self.shell).unwrap()!=0 {')
            edit('self.session = None;', '''inspect_k::ce_shell_detach(&mut self.shell,u32::from(retired.is_some())).unwrap();
            self.session = None;''')
            for old in ['self.closed = None;', 'after(self.closed.take(), open)']:
                edit(old,'inspect_k::ce_shell_exchange_closed(&mut self.shell,0).unwrap();\n        '+old)
        if name=='style_snapshot/mod.rs':
            edit('impl DevStyleSnapshot {','impl DevStyleSnapshot {'+loans)
        else:
            old='self.session = Some(session);'
            edit(old,old+'\n        inspect_k::ce_shell_open(&mut self.shell,1,1).unwrap();')
            old='self.closed = after(self.closed.take(), session.take_layout_retirement());'
            edit(old,old+'\n            inspect_k::ce_shell_exchange_closed(&mut self.shell,u32::from(self.closed.is_some())).unwrap();')
        write(tree/path,code)
