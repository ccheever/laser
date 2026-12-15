        let one=snapshot_abi::code::ce_snapshot_children(
            parent.map_or(0,|p|p.0.saturating_add(1)),arm.map_or(0,|a|a.0.saturating_add(1)),
            self.plan.nodes.len() as u32,self.plan.arms.len() as u32).unwrap();
        self.groups.get(one as usize).map_or(&[],Vec::as_slice)
    }

    pub(super) fn steps(&self, code: Code) -> Result<Rc<[Step]>, String> {
        if let Some(steps) = self.steps_by_code.get(&(code.offset, code.len)) {
            return Ok(steps.clone());
        }
        let mut words=vec![0;2*code.len as usize];
        let mut message=[0;128];
        let n=snapshot_abi::code::ce_snapshot_uncached(self.plan.code(code),&mut words,&mut message).unwrap();
        if n<0 {
            return Err(String::from_utf8(message[..(-n) as usize].to_vec()).unwrap());
        }
        Ok(unpack_steps(&words[..2*n as usize]))
    }

