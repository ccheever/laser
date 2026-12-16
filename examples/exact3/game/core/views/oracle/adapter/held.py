"""Borrow the active LookRows owner for the lifetime of the read."""
def install(src, here, sub, replace):
    path = src/'look_rows.rs'
    text = sub(path.read_text(), '    Vec<Held>,\n    #[cfg(debug_assertions)] std::cell::Cell<(u64, u64)>,',
               '    Vec<Held>,\n    #[cfg(debug_assertions)] std::cell::Cell<(u64, u64)>,\n    ViewsCache,')
    text = sub(text, '        let bytes = data::encode(&value);', '''        #[cfg(debug_assertions)]
        self.2.0.take();
        #[cfg(not(debug_assertions))]
        self.1.0.take();
        let bytes = data::encode(&value);''')
    path.write_text(text + '\n' + (here/'directory.rs').read_text())
    path = src/'view.rs'
    path.write_text(sub(path.read_text(), "look_rows: Option<&'a crate::LookRows>",
                        "look_rows: Option<crate::look_rows::ViewsLoan<'a>>"))
    path = src/'look_read.rs'
    text = path.read_text()
    i = text.index("impl ViewTick<'_>")
    text = text[:i] + replace(text[i:], '        read(', '\n    }', '''        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        match self.look_rows {
            Some(loan) => loan.read::<T>(key),
            None => baked(self.bake, key),
        }
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        baked(T::BAKE, key)''')
    path.write_text(text)

    # GlobalOut, Out and both present branches use the same session root.
    path = src/'look_rows.rs'
    text = replace(path.read_text(), '        crate::look_read::declared::<T>(key);',
                   '\n    }', '        rows.unwrap().views_loan().read::<T>(key)')
    path.write_text(text)

    # The published directory keeps the stale slot index and the live
    # list together. Leave the pre-propagation Hier.breaks queue intact.
    path = src/'present.rs'
    path.write_text(replace(path.read_text(), '/// One pending notification per index',
                            "/// The person's settings", (here/'pending.rs').read_text() + '\n'))
    path = src/'hier.rs'
    text = sub(path.read_text(), '    pending: crate::present::PendingBreaks,\n', '')
    path.write_text(sub(text, 'epochs.pending.push(w.breaks.get_mut(), x);', 'w.breaks.notify(x);'))
    path = src/'world.rs'
    text = sub(path.read_text(), 'breaks: RefCell<Vec<Entity>>,', 'breaks: crate::present::PendingBreaks,')
    path.write_text(sub(text, 'breaks: RefCell::default(),', 'breaks: Default::default(),'))
    path = src/'checkpoints.rs'
    path.write_text(sub(path.read_text(), 'self.world.breaks.get_mut().clear();',
                        'self.world.breaks = Default::default();'))
