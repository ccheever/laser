"""Insert branch observers in the pinned Engine methods in a disposable tree."""
from pathlib import Path


def once(text, key, value):
    assert text.count(key) == 1, key
    return text.replace(key, value)


def stock_post(text):
    text = once(text, '        self.sync_auth_fence();', '''        self.sync_auth_fence();
        let mut path = 1u32;
        let mut raw = false;
        let mut refused = false;
        let captured = self.receiver.captured;
        let shown = matches!(&event, Event::Shown { .. });
        #[cfg(exact_native)]
        let (shown, native, submit, nested) = (
            shown || matches!(&event, Event::Native { .. }), self.view.sites.submit,
            matches!(&event, Event::Submit { .. }),
            matches!(&event, Event::Shown{input,..} if matches!(input.as_ref(), Event::Submit{..})),
        );
        #[cfg(not(exact_native))]
        let (native, submit, nested) = (false, false, false);
        let verdict = (|| {''')
    text = text.replace('return Verdict::WrongSession;', 'path=path*10+8; return Verdict::WrongSession;')
    text = once(text, 'return self.enqueue(', 'path=path*10+3; return self.enqueue(')
    text = once(text, 'if self.refuses_raw_clock(&event) {',
                'let _clock = { path=path*10+2; }; if self.refuses_raw_clock(&event) { raw=true; path=path*10+5;')
    text = once(text, 'if let Some(refused) = self.refused_at_posting(&event) {\n            return refused;',
                'path=path*10+4; if let Some(reason) = self.refused_at_posting(&event) {\n'
                '            refused=true; path=path*10+6; return reason;')
    text = once(text, '\n        self.enqueue(event, false, false)', '''
        path=path*10+3;
        self.enqueue(event, false, false)
        })();
        ce_record(&[true,captured,shown,native,submit,nested,raw,refused], path);
        verdict''')
    return text


def stock_revision(text):
    text = once(text, '        // A timer', '''        let mut path = 0u32;
        let mut ready = false;
        let mut dialog = false;
        let opened = self.session.is_some();
        let held = self.view.status.in_flight();
        #[cfg(test)]
        let blocked = self.tests.seed == Seed::BlockedWalk;
        #[cfg(not(test))]
        let blocked = false;
        let result = (|| {
        // A timer''')
    text = once(text, 'self.collect_host_commands(None);', 'path=1; self.collect_host_commands(None);')
    text = once(text, 'let Some(session)', 'path=path*10+2; dialog=dialog_ready; let Some(session)')
    text = once(text, 'if !self.view.status.ready(session.core())',
                'ready=self.view.status.ready(session.core()); if !ready')
    text = once(text, 'let mut numbers', 'path=path*10+3; let mut numbers')
    text = once(text, 'self.expire_inspector();', 'path=path*10+4; self.expire_inspector();')
    text = once(text, 'return self.walk_native(true);', '{ path=path*10+5; return self.walk_native(true); }')
    text = once(text, 'let next = self.delta(true)?;', 'path=path*10+6; let next = self.delta(true)?;')
    text = once(text, 'self.freeze_revision(next.as_ref())?;', 'path=path*10+7; self.freeze_revision(next.as_ref())?;')
    text = once(text, 'Ok(next)', 'path=path*10+8; Ok(next)')
    return text + '''
        })();
        ce_record(&[false,Self::HOST_REVEALS,held,opened,ready,dialog,blocked,ROUTES,cfg!(exact_native)],path);
        result'''


def instrument(path, adapted=False):
    text = path.read_text()
    for name, file, observe in [('post', 'post', stock_post), ('take_revision', 'revision', stock_revision)]:
        a = text.index('    fn ' + name + '(&mut self, ' if name == 'post' else '    fn take_revision(&mut self)')
        b = text.index('\n    }', a)
        if adapted:
            value = Path('../oracle/adapter', file + '.rs').read_text().rstrip()
            assert value.endswith('\n    }')
            text = text[:a] + value + text[b+6:]
        else:
            text = text[:a] + observe(text[a:b]) + text[b:]
    if not adapted:
        text += '\n' + Path('../oracle/turns/observe.rs').read_text()
    path.write_text(text)
