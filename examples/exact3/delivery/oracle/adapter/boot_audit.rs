// The five methods are extracted unchanged from the pinned boot.rs.
// A memory transaction supplies an owned attempt and records writes.
// The real lock, marker and publication paths run in the Cargo suites.
use super::{Error,Result,Seed};
use delivery_k::boot::{DelAttempt,del_boot_change,del_begin,del_launch_name};
use std::cell::{Cell,RefCell};

type BootId=u64;
struct BootRecord {abnormal:u8,stable:bool}
struct Attempt {stage:BootStage}
struct Delivery {
    launch_owner:Option<()>,
    data:RefCell<(BootRecord,Attempt)>,
    marked:bool,
    read:Cell<bool>,
    wrote:Cell<bool>,
}

include!(env!("BOOT_ORACLE"));

impl Delivery {
    fn change_boot(&self,_:BootId,change:impl FnOnce(&mut BootRecord,&mut Attempt)->Result<()>)->Result<()> {
        let (b,p)=&mut *self.data.borrow_mut();
        change(b,p)?;
        self.wrote.set(true);
        Ok(())
    }
    fn marker_crashed(&self,_:BootId,_:u64)->Result<bool>{
        self.read.set(true);
        Ok(self.marked)
    }
}

pub(super) fn exercise(trials:usize)->[usize;7] {
    let mut random=Seed(0xc45ad4b2b08fb12f);
    let mut counts=[0usize;7];
    for i in 0..trials {
        let epoch=random.next() as u64;
        let mut bytes=[0;32];
        let at=del_launch_name(epoch,&mut bytes).unwrap() as usize;
        assert_eq!(&bytes[at..],format!("launch-{epoch}.lock").as_bytes(),"{i}");
        counts[5]+=1;
        let mut j=[0;20];
        j[3]=1;
        j[4]=(random.next()%2) as u64;
        j[5]=(random.next()%3) as u64;
        j[7]=1;
        j[16]=epoch;
        j[17]=epoch^(random.next()%2) as u64;
        j[18]=random.next() as u64;
        j[19]=j[18]^(random.next()%2) as u64;
        let owner=(j[4]!=0).then_some((j[16],j[18])).filter(|o|o.0==j[17]);
        let open=owner.is_some_and(|o|o.1==j[19] && j[5]!=0);
        let want=if owner.is_none(){1}else if open{8}else{2};
        assert_eq!(del_begin(&mut j,0,false,0).unwrap(),want,"{i} {j:?}");
        assert_eq!(j[12],open as u64,"{i} {j:?}");
        counts[6]+=1;

        let first=match i%5 {0=>0,1=>u64::MAX,_=>random.next() as u64};
        let now=match i%6 {0=>first,1=>first.wrapping_sub(1),2=>first.wrapping_add(29999),
            3=>first.wrapping_add(30000),4=>first.wrapping_add(30001),_=>random.next() as u64};
        let stage=(random.next()%3) as u64;
        let armed=random.next()%2==1;
        let crashed=random.next()%2==1;
        let marked=random.next()%2==1;
        let abnormal=random.next() as u8;
        let stable=random.next()%2==1;
        for action in 1..=5 {
            let b=BootRecord{abnormal,stable};
            let p=Attempt{stage:match stage {
                1=>BootStage::PreFirstPixel{armed,crashed},
                2=>BootStage::PostFirstPixel{first_pixel_ms:first,crashed},
                _=>BootStage::Closed,
            }};
            let mut d=Delivery{launch_owner:Some(()),data:RefCell::new((b,p)),marked,
                read:Cell::new(false),wrote:Cell::new(false)};
            let result=match action {
                1=>d.mark_first_pixel(1,now),
                2=>d.mark_abnormal_exit(1,now),
                3=>d.mark_clean_exit(1),
                4=>d.mark_backgrounded(1),
                _=>d.mark_healthy(1,now),
            };
            let expected=match result{Ok(())=>6,Err(Error::BootStage)=>8,Err(Error::BootTime)=>9,_=>unreachable!()};
            let mut s=[DelAttempt{stage,armed:armed as u64,crashed:crashed as u64,first,
                        abnormal:abnormal.into(),stable:stable as u64,request:0}];
            let mut op=0;
            let (mut read,mut wrote,mut released)=(false,false,false);
            for step in 0..6 {
                op=del_boot_change(&mut s,action,op,now,false,read && marked).unwrap();
                if step<2 {assert_eq!(op,step+1,"{i} {action}");}
                match op {
                    1|2=>{},
                    3=>{assert!(!read && !wrote);read=true;},
                    4=>{assert!(!wrote);wrote=true;},
                    5=>{assert!(wrote && !released);released=true;},
                    _=>break,
                }
            }
            assert_eq!((op,read,wrote,released),(expected,d.read.get(),d.wrote.get(),d.launch_owner.is_none()),
                "{i} {action} {first} {now} {s:?}");
            let (b,p)=d.data.into_inner();
            let x=s[0];
            assert_eq!((x.abnormal,x.stable),(b.abnormal.into(),b.stable as u64),"{i} {action}");
            match p.stage {
                BootStage::Closed=>assert_eq!(x.stage,0,"{i} {action}"),
                BootStage::PreFirstPixel{armed,crashed}=>assert_eq!((x.stage,x.armed,x.crashed),(1,armed as u64,crashed as u64),"{i} {action}"),
                BootStage::PostFirstPixel{first_pixel_ms,crashed}=>assert_eq!((x.stage,x.first,x.crashed),(2,first_pixel_ms,crashed as u64),"{i} {action}"),
            }
            counts[action as usize-1]+=1;
        }
    }
    counts
}
