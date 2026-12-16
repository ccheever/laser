    pub(super) fn classify_rows(&mut self,revision:Revision,accept:bool,old:&[u32],targets:&[u32]){
        let prior=kp::P3ReadStamp{since:self.since.unwrap_or_default().0,accepted:self.since.is_some(),
            classified:self.classified.unwrap_or_default().0,has_classification:self.classified.is_some(),
            current:self.rows_current};
        let mut rows=vec![0;old.len()];
        let mut commands=vec![0;targets.len()];
        let change=kp::p3_retry_update(&prior,revision.0,accept,old,targets,&mut rows,&mut commands).unwrap();
        assert!(!change.refused);
        if change.publish{
            self.retry.clear();
            self.retry.extend_from_slice(&rows[..change.edited as usize]);
            self.retry_targets.clear();
            self.retry_targets.extend_from_slice(&commands[..change.targeted as usize]);
            self.since=change.stamp.accepted.then_some(Revision(change.stamp.since));
            self.rows_current=change.stamp.current;
            self.classified=change.stamp.has_classification.then_some(Revision(change.stamp.classified));
        }
    }
    pub fn accepted(&mut self,revision:Revision){
        self.classify_rows(revision,true,&[],&[]);
    }
