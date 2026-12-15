"""Bind generic Rust callbacks to the K request and completion protocol."""
from pathlib import Path
from harvest import splice

def adapt(auth):
    assert auth.count(', serde::Serialize, serde::Deserialize')==1
    auth=auth.replace(', serde::Serialize, serde::Deserialize','')
    auth+=Path('oracle/adapter/stamp.rs').read_text()
    auth=auth.replace('use core::sync::atomic::{AtomicU64, Ordering};','')
    auth=auth.replace('BuildHasher, Hasher, RandomState','BuildHasher, RandomState')
    auth=auth.replace('CapabilityInfo, Class, Kind','CapabilityInfo, Kind')
    auth=splice(auth,'pub fn construction(', """
        static SERIAL: std::sync::Mutex<u64>=std::sync::Mutex::new(0);
        let mut lock=None;
        let mut state=[0,self.stamp.map_or(0,|s|s.0.get()),self.generation,0,0];
        let mut done=0;
        loop {
            done=ea_k::ea_mint_step(done,&mut state).unwrap();
            match done {
                0=>break,
                1=>{let serial=SERIAL.lock().unwrap();state[0]=*serial;lock=Some(serial);}
                2=>{
                    let entropy=RandomState::new();
                    state[3]=entropy.hash_one(0u64);
                    state[4]=entropy.hash_one(1u64);
                }
                3=>{*lock.take().unwrap()=state[0];}
                4=>drop(lock.take()),
                _=>panic!("reply construction identity space exhausted"),
            }
        }
        self.stamp=NonZeroU64::new(state[1]).map(ReplyStamp);
        self.generation=state[2];
        Construction{session,generation:self.generation,stamp:self.stamp.unwrap()}
    """)
    auth=splice(auth,'fn issue_kind(', """
        let c=self.construction(session);
        let (tag,recovery)=match kind {Kind::OneShot=>(0,0),Kind::Durable(r)=>(2,r as u32),_=>unreachable!()};
        let mut words=[0;7];
        assert!(ea_k::ea_issue_words(c.session,c.generation,c.stamp.0.get(),ticket,owner,tag,recovery,&mut words).unwrap());
        let [session,generation,stamp,ticket,owner,k,r]=words;
        let kind=match (k,r) {
            (0,0)=>Kind::OneShot,(2,0)=>Kind::Durable(Recovery::Idempotent),
            (2,1)=>Kind::Durable(Recovery::Unknown),_=>unreachable!()
        };
        (CapabilityInfo{session,generation,ticket,owner,kind}, ReplyStamp(NonZeroU64::new(stamp).unwrap()))
    """)
    auth=splice(auth,'pub fn check_construction(', """
        let stamp=self.stamp.map_or(0,|s|s.0.get());
        let mut done=0;
        let mut enable=false;
        loop {
            let code=ea_k::ea_compare_step(session,self.generation,stamp,construction.session,
                construction.generation,construction.stamp.0.get(),done,enable).unwrap();
            enable=match code {
                0=>return Ok(()),5=>return Err(Verdict::WrongSession),6=>return Err(Verdict::StaleGeneration),
                256=>compares(Comparison::Session),257=>compares(Comparison::Generation),
                258=>compares(Comparison::Stamp),_=>unreachable!()
            };
            done=code-255;
        }
    """)
    for name,durable in [('admit','false'),('admit_durable','true')]:
        auth=splice(auth,'pub fn '+name+'(', """
        let tag=match info.kind {Kind::OneShot=>0,Kind::Subscription=>1,Kind::Durable(_)=>2};
        let next=ea_k::ea_ticket_request(session,self.generation,self.stamp.map_or(0,|s|s.0.get()),
            info.session,info.generation,stamp.0.get(),info.ticket,info.owner,tag,DURABLE).unwrap();
        match next {
            5=>return Verdict::WrongSession,6=>return Verdict::StaleGeneration,
            15=>return Verdict::CommitRefused,256=>(),_=>unreachable!()
        }
        let ticket=issued(info.ticket);
        let (owner,value)=ticket.unwrap_or((0,Verdict::UnknownCapability));
        match ea_k::ea_owner_status(info.owner,owner,ticket.is_some(),value as u32).unwrap() {
            8=>Verdict::OwnerGone,11=>Verdict::UnknownCapability,code=>{assert_eq!(code,value as u32);value}
        }
    """.replace('DURABLE',durable))
    auth=splice(auth,'pub fn scene_generation(', """
        match ea_k::ea_scene_generation(self.0.get()).unwrap() {
            0=>Err("scene construction generations exhausted; restart the process".into()),
            n=>Ok(n)
        }
    """)
    return splice(auth,'pub fn rotate(', """
        let mut words=[self.stamp.map_or(0,|s|s.0.get()),self.generation];
        assert!(ea_k::ea_fence(&mut words).unwrap());
        self.stamp=NonZeroU64::new(words[0]).map(ReplyStamp);
        self.generation=words[1];
    """)
