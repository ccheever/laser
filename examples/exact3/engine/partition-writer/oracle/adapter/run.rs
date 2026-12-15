        let (mut wait,mut debt)=(Wait::No,[0u32]);
        while self.take(wait,&mut writer,callbacks){
            let step=match writer.step(){
                Served::Answered(answer)=>{self.answered(answer,callbacks);0}
                Served::Ran=>1, Served::Owed=>2, Served::Waiting=>3, Served::Idle=>4,
            };
            wait=match ffi::pw_wait(&mut debt,step).unwrap(){
                0=>Wait::No,1=>Wait::Post,2=>Wait::Rest,_=>unreachable!()
            };
            #[cfg(test)]
            if step==2 || step==3 {
                match self.lock().seed{
                    crate::tests::Seed::BlockOwed=>wait=Wait::Post,
                    crate::tests::Seed::Restless if step==2=>wait=Wait::No,
                    _=>{}
                }
            }
        }
