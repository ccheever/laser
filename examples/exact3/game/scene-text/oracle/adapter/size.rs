    fn shape_size(&mut self,node:u32)->Option<u64>{
        #[cfg(debug_assertions)]
        let scan=self.seed.variants_scanned;
        #[cfg(not(debug_assertions))]
        let scan=false;
        let mut visited=[0];
        let result=st_k::st_shape_size(&self.packed.nodes,&self.packed.members,node,scan,&mut self.shape_sizes,&mut visited).unwrap();
        #[cfg(debug_assertions)]
        if let Some(work)=&self.seed.work{
            work.shape_nodes.set(work.shape_nodes.get()+visited[0]);
        }
        match result{
            0=>Some(self.shape_sizes[node as usize]),
            1=>None,
            _=>panic!("shape size status {result}"),
        }
    }
