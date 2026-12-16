"""K carries poison across unwinding. Rust keeps the names and runs typed code."""


def install(src, stock, replace, body):
    s = (src/'column.rs').read_text()
    s = s.replace('refused: Cell<bool>', 'state: Cell<u32>')
    s = body(s, 'advance', '''
        let next = crate::k::gs_advance(self.revision.get()).unwrap();
        if next == 0 { panic!("attempt to add with overflow"); }
        self.revision.set(next);
        next''')
    s = body(s, 'poisoned', '''
        match crate::k::gs_change(self.state.get(), 0, self.work.fault(Fault::ForgetPoison)).unwrap() {
            0 => None,
            _ => self.changing.get(),
        }''')
    s = s.replace('self.refused.set(true);',
                  'self.state.set(crate::k::gs_change(self.state.get(), 2, false).unwrap());')
    s = replace(s, '        self.changing.set(Some((what, component)));', '        out\n    }', '''
        self.state.set(crate::k::gs_change(self.state.get(), 1, false).unwrap());
        self.changing.set(Some((what, component)));
        let out = step();
        let state = crate::k::gs_change(self.state.get(), 3, self.work.fault(Fault::ReturnClearsPoison)).unwrap();
        self.state.set(state);
        if state & 1 != 0 { refuse_poisoned(what, component); }
        self.changing.set(None);
''')
    (src/'column.rs').write_text(s)
    path = src/'lib.rs'
    s = path.read_text()
    s = replace(s, '        assert_ne!(s, d,', '\n    }\n\n    /// The fallback column slot', '''
        let a = &self.columns[s].table;
        let b = &self.columns[d].table;
        let left = (std::mem::size_of::<S>(), std::mem::align_of::<S>());
        let right = (std::mem::size_of::<D>(), std::mem::align_of::<D>());
        let action = self.bases.borrow_mut().gs_schema_bind(0, s as u32, d as u32, left.0 as u64, right.0 as u64,
            left.1 as u64, right.1 as u64, self.columns[d].kind().class() == Class::Derived,
            Rc::strong_count(&a.kind) as u64, a.len() as u64,
            Rc::strong_count(&b.kind) as u64, b.len() as u64).unwrap();
        match action {
            0 => (),
            1 => { assert_ne!(s, d, "`{}` cannot fall back to itself", type_name::<D>()); unreachable!() }
            2 => { assert_eq!(left, right, "`{}` and `{}` differ in layout", type_name::<S>(), type_name::<D>()); unreachable!() }
            3 => panic!("`{}` is not a derived column", type_name::<D>()),
            4 => panic!("fallback chains are not allowed"),
            5 => panic!("`{}` already falls back to another column", type_name::<D>()),
            6 => return,
            7 => exact_game_data::refusal::fallback_captured(a.kind.name),
            8 => exact_game_data::refusal::fallback_populated(a.kind.name),
            9 => exact_game_data::refusal::fallback_captured(b.kind.name),
            10 => exact_game_data::refusal::fallback_populated(b.kind.name),
            _ => unreachable!(),
        }
''')
    s = replace(s, '        column.has(entity.index)\n            ||', '\n    }', """
        let own = column.has(entity.index);
        let fb = self.fallback_of(column);
        k::gs_store_route(own, fb.is_some(),
            !own && fb.is_some_and(|f| f.has(entity.index))).unwrap() != 0""")
    s = s.replace('if !own && !fb.is_some_and(|f| f.has(entity.index)) {', """
        let route = k::gs_store_route(own, fb.is_some(),
            !own && fb.is_some_and(|f| f.has(entity.index))).unwrap();
        if route == 0 {""")
    s = s.replace('Some(if own {', 'Some(if route == 2 {')
    path.write_text(s)
    import runpy
    from pathlib import Path
    runpy.run_path(str(Path(__file__).with_name('adapter')/'column.py'))['install'](src, replace, body)
    runpy.run_path(str(Path(__file__).with_name('schema.py')))['install'](src, replace)
    runpy.run_path(str(Path(__file__).with_name('adapter')/'state.py'))['install'](src, replace, body)
    runpy.run_path(str(Path(__file__).with_name('adapter')/'graph.py'))['install'](src, replace)
    runpy.run_path(str(Path(__file__).with_name('history.py')))['install'](src, replace, body)
