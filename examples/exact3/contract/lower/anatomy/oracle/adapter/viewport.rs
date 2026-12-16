    fn viewport(&self, e: &Expr, held: &[String]) -> bool {
        let mut input = super::AnatomyInput::new(e, &[]);
        let names: Vec<_> = held.iter().map(|s| input.name(s)).collect();
        let mut returns = Vec::new();
        for summary in self.fns {
            let name = input.name(&summary.name);
            for &i in &summary.returns {
                returns.extend([name, u32::try_from(i).unwrap()]);
            }
        }
        let n = input.nodes.len();
        match cl_ffi::cl_anatomy_viewport(
            &input.data, &input.bindings, &names, &returns, &mut vec![0; n*4], &mut vec![0; n],
        ).unwrap() {
            0 => false,
            1 => true,
            _ => panic!("invalid viewport projection"),
        }
    }
