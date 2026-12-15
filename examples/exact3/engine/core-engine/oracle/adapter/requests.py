"""Translate K lifecycle actions to the corresponding typed Engine loans."""


def install(text, replace):
    def method(name, op, expected, blocked, args=''):
        nonlocal text
        at = text.index('    fn ' + name + '(', text.index('impl<E: CoreLifecycle, P: LifecyclePublisher<E>> Engine for'))
        end = text.index('\n    }', at)
        body = text[at:end]
        if args:
            action = f'        self.ce_direct({op}, |engine, _| engine.{args})'
            if name == 'resize_recorded':
                action += '.unwrap_or_else(|v| (v, None))'
            elif name == 'sync':
                action += '?'
            else:
                action += '.unwrap_or_else(|v| v)'
            result = body[:body.index('        if self.suspended()')] + action
        elif blocked is None:
            result = body.replace('        self.engine.', f'        assert_eq!(self.ce_request({op}), 3);\n        self.engine.')
        else:
            result = replace(body, '        if self.suspended() {', f'''        let action = self.ce_request({op});
        if action == {blocked} {{''')
            result = replace(result, '\n        }\n', f'\n        }}\n        assert_eq!(action, {expected});\n')
        assert result != body, name
        text = text[:at] + result + text[end:]

    text = replace(text, '    fn reply(\n', '''    fn ce_request(&self, op: u32) -> u32 {
        k::ce_lifecycle_request(&self.queue, op).unwrap()
    }

    fn ce_direct<T>(&mut self, op: u32, invoke: impl FnOnce(&mut E, &mut P) -> T) -> Result<T, Verdict> {
        match self.ce_request(op) {
            2 => {
                self.drain_before_direct()?;
                Ok(self.drive(invoke))
            }
            4 => Err(Verdict::Suspended),
            action => panic!("unexpected direct request {action}"),
        }
    }

    fn reply(
''')
    text = replace(text, '        if self.suspended() {\n            let info = E::info(capability);',
                   '''        let action = self.ce_request(11);
        if action == 8 {
            let info = E::info(capability);''')
    text = replace(text, '        admit(&mut self.engine)', '''        assert_eq!(action, 3);
        admit(&mut self.engine)''')
    text = replace(text, '''    fn completions_held(&self) -> bool {
        self.suspended()
    }''', '''    fn completions_held(&self) -> bool {
        match self.ce_request(13) {
            9 => true,
            10 => false,
            action => panic!("unexpected hold request {action}"),
        }
    }''')
    method('run', 0, 1, 4)
    for op, args in enumerate(('sync(question)', 'resize(viewport)', 'resize_recorded(viewport, recorded)',
                               'resize_with_insets(viewport, insets)', 'resize_with_sample(sample)'), 1):
        method(args.split('(')[0], op, 2, 4, args)
    for name, op, blocked in [('open', 6, 5), ('take_work', 7, 6), ('take_calls', 8, 6),
                              ('live_clock', 9, 4), ('armed_deadline', 10, 7), ('post_deadline', 12, 8),
                              ('take_cancelled', 14, None), ('deadline', 15, None)]:
        method(name, op, 3, blocked)
    assert 'if self.suspended()' not in text
    return text
