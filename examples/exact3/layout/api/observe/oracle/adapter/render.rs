impl Dump {
    fn render(&self)->String {
        let mut order=vec![0;self.rows.len()/14];
        let mut owners=vec![0;order.len()+self.questions.len()/3+self.held.len()+1];
        let mut bytes=vec![0;self.data.len()+512];
        loop {
            let needed=observe_k::la_layout_job_state_text(&self.m,&self.rows,&self.questions,&self.counts,&self.checks,
                &self.pending,&self.held,&self.data,&mut order,&mut owners,&mut bytes).unwrap();
            let n=u32::try_from(needed).expect("dump output exceeds the byte loan") as usize;
            assert_ne!(n,0);
            if n<=bytes.len() {
                bytes.truncate(n);
                return String::from_utf8(bytes).unwrap();
            }
            bytes.resize(n,0);
        }
    }
}
