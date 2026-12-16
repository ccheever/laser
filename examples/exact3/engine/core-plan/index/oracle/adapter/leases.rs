    // Rust roots foreign Rc objects. K decides every slot allocation,
    // release, checkpoint, row mapping and return order.
    fn bind(&mut self, message: Message, inputs: &[Rc<str>]) {
        let mut edits = vec![0; message[7] as usize];
        if edits.is_empty() {
            return;
        }
        assert!(self.owner.get_mut().bindings(0, &mut edits).unwrap());
        // Grow in pages so binding a new Rc never moves all live roots.
        self.roots.resize_with((message[6] as usize).div_ceil(PAGE),
            || Box::new(core::array::from_fn(|_| None)));
        for edit in edits {
            let slot = (edit >> 32) as usize;
            self.roots[slot / PAGE][slot % PAGE] = inputs.get(edit as u32 as usize).cloned();
        }
    }

    fn root(&self, id: usize) -> &Rc<str> {
        self.roots[id / PAGE][id % PAGE].as_ref().unwrap()
    }

    pub(crate) fn order(&self) -> Rc<[Rc<str>]> {
        let mut ids = vec![0; self.call(36, 0)[1] as usize];
        assert!(self.owner.borrow_mut().leases(0, &mut ids).unwrap());
        ids.into_iter().map(|id| self.root(id as usize).clone()).collect()
    }

    pub(crate) fn shared_key(&self, i: usize) -> Option<&Rc<str>> {
        let m = self.call(48, number(i));
        (m[0] != 0).then(|| self.root(m[1] as usize))
    }
