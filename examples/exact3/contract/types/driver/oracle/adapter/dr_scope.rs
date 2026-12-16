impl Scope {
    /// Borrow the name of the enclosing component.
    pub fn component(&self) -> &str {
        let n = dr::word(dr::k::ct_driver_stack, &[8], &self.component);
        &self.component[..n as usize]
    }
    /// Append a completed origin write to this branch.
    pub fn push_write_id(&mut self, site: Span, local: u32) {
        let [a, b, c, d] = dr_input::span(site);
        let (_, row) = dr::ask(
            dr::k::ct_driver_stack,
            &[9, a, b, c, d, local],
            &[],
            "",
            "",
            &[],
        );
        self.write_ids.extend(dr::cells(&row))
    }
    /// Find the last local written at a site.
    pub fn write_id(&self, site: Span) -> Option<u32> {
        let mut p = vec![2];
        p.extend(dr_input::span(site));
        p.extend_from_slice(&self.write_ids);
        let (_, b) = dr::ask(dr::k::ct_driver_scope, &p, &[], "", "", &[]);
        let id = dr::cells(&b).next();
        id
    }
    /// Enter an action body.
    pub fn enter_action(&mut self) {
        self.action = dr::stack(&[4]) != 0
    }
    /// Return to the surrounding component.
    pub fn leave_action(&mut self) {
        self.action = dr::stack(&[5]) != 0
    }
    /// Whether the body grants access to geometry.
    pub fn in_action(&self) -> bool {
        dr::stack(&[6, self.action as u32]) != 0
    }
    fn install_frame(&mut self, kind: u32, names: Vec<(String, Ref, Ty)>) {
        if kind != 0 {
            self.frames.push(Arc::new(Frame::new(names, kind == 2)))
        }
    }
    /// Push an ordinary frame.
    pub fn push(&mut self, names: Vec<(String, Ref, Ty)>) {
        self.install_frame(dr::stack(&[0]), names)
    }
    /// Push a region with an optional binding.
    pub fn push_region(&mut self, name: Option<(String, Ref, Ty)>) {
        self.install_frame(dr::stack(&[1]), name.into_iter().collect())
    }
    /// Push an item and an optional named index.
    pub fn push_each(&mut self, item: &str, index: Option<&str>, ty: Ty) {
        let (kind, out) = dr::ask(
            dr::k::ct_driver_stack,
            &[2, index.is_some() as u32],
            &[],
            "",
            "",
            &[],
        );
        let mut t = Some(ty);
        let names = dr::cells(&out)
            .map(|tag| match tag {
                7 => (item.into(), Ref::Item(0), t.take().unwrap()),
                8 => (index.unwrap().into(), Ref::Index(0), Ty::Number),
                _ => unreachable!(),
            })
            .collect();
        self.install_frame(kind, names)
    }
    /// Offer eligible value names to the syntax spelling service.
    pub fn suggest(&self, key: &str) -> Option<&str> {
        let names = self
            .frames
            .iter()
            .flat_map(|f| &f.names)
            .filter_map(|(n, _, t)| {
                (dr::word(dr::k::ct_driver_scope, &[3, dr_input::tag(t)], n) != 0)
                    .then_some(n.as_str())
            });
        contract_syntax::suggestion(key, names)
    }
    pub(crate) fn push_name_at(&mut self, at: usize, entry: (String, Ref, Ty)) {
        // MAX is outside every representable frame range. Preserve the
        // original host index for the panic before detaching a shared frame.
        let count = u32::try_from(self.frames.len()).expect("frame count exceeds K range");
        let index = u32::try_from(at).unwrap_or(u32::MAX);
        let slot = dr::stack(&[7, count, index]);
        let Some(i) = slot.checked_sub(1) else {
            panic!("index out of bounds: the len is {count} but the index is {at}");
        };
        Arc::make_mut(&mut self.frames[i as usize]).push_name(entry)
    }
    /// Drop the innermost frame, if present.
    pub fn pop(&mut self) {
        let count = u32::try_from(self.frames.len()).expect("frame count exceeds K range");
        self.frames.truncate(dr::stack(&[3, count]) as usize)
    }
    /// Number of live region frames.
    pub fn region_depth(&self) -> u32 {
        dr::word(
            dr::k::ct_driver_scope,
            &dr_input::frame_rows(self, None),
            "",
        )
    }
    /// Resolve a binding and borrow its type.
    pub fn lookup(&self, name: &str) -> Option<(Ref, &Ty)> {
        let p = dr_input::frame_rows(self, Some(name));
        let mut out = [0; 8];
        let r = dr::k::ct_driver_scope(&p, &[], &[], &[], &[], &mut [], &mut out).unwrap();
        let at = ((r >> 32) as usize).checked_sub(1)?;
        let mut v = dr::cells(&out);
        let i = v.next().unwrap() as usize;
        let id = v.next().unwrap();
        let (_, reference, ty) = &self.frames[at].names[i];
        let make: fn(u32) -> Ref = match reference {
            Ref::Slot(_) => Ref::Slot,
            Ref::Derive(_) => Ref::Derive,
            Ref::Resource(_) => Ref::Resource,
            Ref::Mutation(_) => Ref::Mutation,
            Ref::Action(_) => Ref::Action,
            Ref::Prop(_) => Ref::Prop,
            Ref::Param(_) => Ref::Param,
            Ref::Item(_) => Ref::Item,
            Ref::Index(_) => Ref::Index,
            Ref::Bound(_) => Ref::Bound,
            Ref::Local(_) => Ref::Local,
        };
        Some((make(id), ty))
    }
}
