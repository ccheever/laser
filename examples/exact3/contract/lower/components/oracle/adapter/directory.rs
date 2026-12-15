#[derive(Default)]
pub(crate) struct Directory<'a> {
    pool: Vec<u8>,
    sites: Vec<u32>,
    keys: Vec<u32>,
    components: Vec<&'a Component>,
    rows: Vec<cl_ffi::ffi::ClCompiledDef>,
    ranges: Vec<cl_ffi::ffi::ClRange>,
    payload: Vec<u32>,
    handles: Vec<u32>,
    loans: Vec<Option<Mappings<'a>>>,
}

fn context_bits(ctx: ContextKey) -> u32 {
    u32::from(ctx.a11y_merged) + 2 * u32::from(ctx.popover_child)
}

fn member(base: &str, name: &str, mode: u32, arg: u32) -> String {
    let mut bytes = vec![0; base.len() + name.len() + 16];
    let end =
        cl_ffi::ffi::cl_components_member(base.as_bytes(), name.as_bytes(), mode, arg, &mut bytes)
            .unwrap();
    assert_ne!(end, u32::MAX);
    bytes.truncate(end as usize);
    String::from_utf8(bytes).unwrap()
}

impl<'a> Directory<'a> {
    fn name(&mut self, s: &str) -> [u32; 2] {
        let start = self.pool.len();
        self.pool.extend_from_slice(s.as_bytes());
        [start.try_into().unwrap(), s.len().try_into().unwrap()]
    }
    fn sites(&mut self, sites: &BTreeMap<(String, Span), ContextKey>) {
        for ((s, sp), &ctx) in sites {
            let [offset, len] = self.name(s);
            self.sites.extend([
                offset,
                len,
                sp.line,
                sp.col,
                sp.end_col,
                sp.source_id,
                context_bits(ctx),
            ]);
        }
    }
    fn add(&mut self, def: BodyLoan<'a>) {
        let ordinal = self.rows.len();
        let key = context_bits(def.context);
        let [offset, len] = self.name(&def.component.name);
        let start = self.payload.len();
        let lengths = [
            def.props.len(),
            def.action_props.len(),
            def.slots.len(),
            def.local_actions.len(),
            def.derives.len(),
        ]
        .map(|n| u32::try_from(n).unwrap());
        self.payload
            .extend(def.props.iter().map(|p| p.map_or(u32::MAX, |id| id.0)));
        self.payload.extend(
            def.action_props
                .iter()
                .map(|p| p.map_or(u32::MAX, |id| id.0)),
        );
        self.payload.extend(def.slots.iter().map(|id| id.0));
        self.payload.extend(def.local_actions.iter().map(|id| id.0));
        self.payload
            .extend(def.derives.iter().map(|&i| u32::try_from(i).unwrap()));
        self.rows.push(Default::default());
        self.ranges.resize(5 * self.rows.len(), Default::default());
        let header = [
            def.id.0,
            def.ci.try_into().unwrap(),
            def.arm.0,
            def.instance,
            key,
            def.framed.into(),
        ];
        assert_eq!(
            cl_ffi::ffi::cl_components_publish(
                &header,
                &lengths,
                start.try_into().unwrap(),
                self.payload.len().try_into().unwrap(),
                ordinal as u32,
                &mut self.rows,
                &mut self.ranges
            )
            .unwrap(),
            0
        );
        self.components.push(def.component);
        self.keys.extend([offset, len, key]);
    }
    fn find(&self, name: &str, s: Span) -> Option<BodyLoan<'a>> {
        let id = cl_ffi::ffi::cl_components_lookup(
            &self.pool,
            &self.sites,
            &self.keys,
            name.as_bytes(),
            &[s.line, s.col, s.end_col, s.source_id],
        )
        .unwrap();
        assert_ne!(id, u32::MAX);
        id.checked_sub(1).map(|i| self.get(i as usize))
    }
    fn get(&self, index: usize) -> BodyLoan<'a> {
        let r = self.rows[index];
        let values = |i: u32| {
            let range = self.ranges[i as usize];
            self.payload[range.start as usize..][..range.length as usize]
                .iter()
                .copied()
        };
        BodyLoan {
            id: ComponentDefsId(r.id),
            ci: r.ci as usize,
            arm: ArmsId(r.arm),
            instance: r.instance,
            context: ContextKey {
                popover_child: r.context & 2 != 0,
                a11y_merged: r.context & 1 != 0,
            },
            props: values(r.props)
                .map(|x| (x != u32::MAX).then_some(DerivesId(x)))
                .collect(),
            action_props: values(r.action_props)
                .map(|x| (x != u32::MAX).then_some(ActionsId(x)))
                .collect(),
            slots: values(r.slots).map(SlotsId).collect(),
            local_actions: values(r.local_actions).map(ActionsId).collect(),
            derives: values(r.derives).map(|i| i as usize).collect(),
            framed: r.framed != 0,
            component: self.components[r.component as usize],
        }
    }
    fn store(&mut self, id: u32, tables: Mappings<'a>) {
        if self.handles.len() <= id as usize {
            self.handles.resize(id as usize + 1, 0);
        }
        self.loans.push(None);
        self.restore(id, self.loans.len() as u32, tables);
    }
    fn restore(&mut self, id: u32, index: u32, tables: Mappings<'a>) {
        self.loans[index as usize - 1] = Some(tables);
        assert_eq!(
            cl_ffi::ffi::cl_components_mapping(&mut self.handles, id, index).unwrap(),
            0
        );
    }
    fn take(&mut self, id: u32) -> Option<(u32, u32, Mappings<'a>)> {
        let index = cl_ffi::ffi::cl_components_mapping(&mut self.handles, id, 0).unwrap();
        let at = index.checked_sub(1)?;
        Some((id, index, self.loans[at as usize].take().unwrap()))
    }
}

// class.rs inspects views through both iter() and IntoIterator.
pub(crate) struct ViewLoan<'a> {
    pub(crate) component: &'a Component,
}
impl<'a> Directory<'a> {
    fn views(&self) -> impl Iterator<Item = ((&'a String, u32), ViewLoan<'a>)> + '_ {
        self.rows.iter().map(|r| {
            let component = self.components[r.component as usize];
            ((&component.name, r.context), ViewLoan { component })
        })
    }
}
impl<'a, 'b> IntoIterator for &'b Directory<'a> {
    type Item = ((&'a String, u32), ViewLoan<'a>);
    type IntoIter = std::vec::IntoIter<Self::Item>;
    fn into_iter(self) -> Self::IntoIter {
        self.views().collect::<Vec<_>>().into_iter()
    }
}

impl<'a> Directory<'a> {
    pub(crate) fn iter(&self) -> impl Iterator<Item = ((String, u32), ViewLoan<'a>)> + '_ {
        self.views()
            .map(|((name, ctx), view)| ((name.clone(), ctx), view))
    }
}
