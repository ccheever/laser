"""Install CoreLifecycle for the core and its drawing wrapper."""


def install(src, replace, *, drawing=True):
    # Both implementations own one selected engine in this Rust wrapper.
    # K selects the follow-up action for a successful posted resize.
    for name in (('lifecycle', 'drawing') if drawing else ('lifecycle',)):
        path = src / (name + '.rs')
        text = path.read_text()
        start = text.rindex('    fn apply_posted_viewport(')
        body = text.index('\n', start)
        end = text.index('\n    }', body)
        receiver = 'self' if name == 'lifecycle' else 'self.core'
        bind = 'ce_bindings::ce_hook_core(owner)'
        step = ''
        if name == 'drawing':
            bind = 'ce_bindings::ce_hook_drawing(owner, ce_bindings::CeCoreDrawing { engine: 1, ..Default::default() })'
            step = '2 => self.committed_inputs(),'
        code = f"""
        let owner = ce_bindings::CeLifecycle {{ engine: 1, ..Default::default() }};
        let target = {bind}.unwrap();
        let mut action = 0;
        let mut verdict = None;
        loop {{
            action = ce_bindings::ce_hook_resize(&target, action, verdict == Some(Verdict::Accepted)).unwrap();
            match action {{
                0 => return verdict.unwrap(),
                1 => verdict = Some({receiver}.resize_viewport_posted(viewport)),
                {step}
                _ => panic!("invalid posted resize"),
            }}
        }}"""
        path.write_text(text[:body] + code + text[end:])
    path = src / 'clock_arm.rs'
    path.write_text(replace(path.read_text(),
        '''let start=ce_bindings::ce_since(self.log.forgotten,from,self.log.turns.len().try_into().unwrap()).unwrap();
        &mut self.log.turns[start as usize..]''',
        '''let span = ce_bindings::ce_turn_suffix(self.log.forgotten, self.log.turns.len().try_into().unwrap(), from).unwrap();
        &mut self.log.turns[span.first as usize..][..span.count as usize]'''))
