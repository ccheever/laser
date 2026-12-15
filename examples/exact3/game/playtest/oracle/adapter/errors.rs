    pub(crate) fn parts(&self)->(u32,&str,u64,u64){
        use PlaytestError::*;
        match self{
            InitFailed(m)=>(0,m,0,0),
            BudgetExceeded{requested,limit}=>(1,"",*requested,*limit),
            InvalidStopCondition(s)=>(2,s,0,0),
            NonFiniteInput(s)=>(3,s,0,0),
            InvalidScale(s)=>(4,s,0,0),
            InvalidCoordinate(s)=>(5,s,0,0),
            InputRefused(s)=>(6,s,0,0),
            CheckpointLimitReached{limit}=>(7,"",*limit as u64,0),
            UnknownCheckpoint(s)=>(8,s,0,0),
            PausedWorldCannotExportDrive{tick}=>(9,"",tick.0,0),
            NoLookProvider=>(10,"",0,0),
            OwnerNotVisible(s)=>(11,s,0,0),
            OwnerOccluded{occluders}=>(12,"",occluders.len() as u64,0),
            GestureOwned{player,owner}=>(13,owner,*player as u64,0),
            GestureRetired(s)=>(14,s,0,0),
            InvalidGestureId(s)=>(15,s,0,0),
            InvalidJson(s)=>(16,s,0,0),
            LineTooLarge{bytes,limit}=>(17,"",*bytes as u64,*limit as u64)
        }
    }

    pub fn default_phase(&self)->ErrorPhase{
        [ErrorPhase::Parse,ErrorPhase::Validate,ErrorPhase::Execute][pt::pt_default_phase(self.parts().0,false).unwrap() as usize]
    }
}

impl fmt::Display for PlaytestError{
    fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{
        let (tag,s,a,b)=self.parts();
        let mut dst=vec![0;s.len()+192];
        let n=pt::pt_message(tag,s.as_bytes(),a,b,&mut dst).unwrap();
        f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap())
    }
}
