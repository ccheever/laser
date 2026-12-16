"""One local handle per external singleton in the Rust ABI bridge."""


def retirement(text, replace):
    text = replace(text, '    retired: bool,', '    shell: ce_bindings::CeEngine,')
    text = replace(text, '1 => self.retired = true,', '''1 => {
                    ce_bindings::ce_shell_retire(&mut self.shell).unwrap();
                }''')
    text = replace(text, 'self.session.is_some(), self.closed.is_some(),',
                   'self.shell.session != 0, self.shell.closed != 0,', 2)
    text = replace(text, '                    self.session = None;', '''                    ce_bindings::ce_shell_detach(&mut self.shell, u32::from(retired.is_some())).unwrap();
                    self.session = None;''')
    text = replace(text, '4 => self.closed = None,', '''4 => {
                    ce_bindings::ce_shell_exchange_closed(&mut self.shell, 0).unwrap();
                    self.closed = None;
                }''')
    text = replace(text, '3 => return self.closed.take(),', '''3 => {
                    ce_bindings::ce_shell_exchange_closed(&mut self.shell, 0).unwrap();
                    return self.closed.take();
                }''')
    return replace(text, '4 => return after(self.closed.take(), open),', '''4 => {
                    ce_bindings::ce_shell_exchange_closed(&mut self.shell, 0).unwrap();
                    return after(self.closed.take(), open);
                }''')


def launch(text, replace, assignment):
    old = 'self.closed = after(self.closed.take(), session.take_layout_retirement());'
    text = replace(text, old, old + '''
            ce_bindings::ce_shell_exchange_closed(&mut self.shell, u32::from(self.closed.is_some())).unwrap();''')
    return replace(text, assignment, assignment + '''
            ce_bindings::ce_shell_open(&mut self.shell, 1, 1).unwrap();''')


def install(code, src, replace):
    code = retirement(code, replace)
    code = replace(code, '            retired: false,', '''            shell: ce_bindings::ce_shell_new(
                id, 1, 1, 1, 1, u32::from(cfg!(exact_back_fence_active)),
                u32::from(cfg!(not(exact_core_no_std))), u32::from(reply_epoch.is_some()),
                1, 1, 1, 1, 1, u32::from(cfg!(not(exact_core_no_std))),
                u32::from(cfg!(all(feature = "app-modules", not(exact_core_no_std)))),
                u32::from(cfg!(not(exact_core_no_std))),
            ).unwrap(),''')
    code = replace(code, 'ce_install_clock(self.retired,', 'ce_install_clock(self.shell.retired != 0,')
    code = replace(code, 'self.session.is_some(), url.as_bytes()', 'self.shell.session != 0, url.as_bytes()')
    terminal = src / 'terminal_reload.rs'
    terminal.write_text(launch(terminal.read_text(), replace, 'self.session = Some(session);'))
    return launch(code, replace, 'self.session = Some(launch.take().unwrap().unwrap());')
