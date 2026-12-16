            let based=self.view.scene.based();
            let cached=self.view.scene.acknowledged_tables().is_some();
            let prior=if k::ce_publish_base(self.view.last.is_some(),based,cached).unwrap()==2 {
                publication::extent(&self.view.last.as_ref().unwrap().tables).0
            }else{0};
            let mut counts=[0;3];
            let fits=k::ce_publish_work(true,based,cached,self.view.last.is_some(),entries,bytes,
                self.view.held.0,prior,&mut counts).unwrap();
            c.bytes_copied+=if fits {counts[1]} else {2*counts[1]};
            c.entries_compared+=if fits {counts[0]} else {entries+counts[0]};
