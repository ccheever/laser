            let based=self.view.scene.based();
            let cached=self.view.scene.acknowledged_tables().is_some();
            let prior=if k::ce_publish_base(self.view.last.is_some(),based,cached).unwrap()==2 {
                publication::extent(&self.view.last.as_ref().unwrap().tables).0
            }else{0};
            let mut counts=[0;3];
            assert!(k::ce_publish_work(true,based,cached,self.view.last.is_some(),entries,bytes,
                self.view.held.0,prior,&mut counts).unwrap());
            c.entries_compared+=counts[0];
            c.bytes_copied+=counts[1];
