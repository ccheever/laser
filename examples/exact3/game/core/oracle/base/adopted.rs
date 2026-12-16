use exact_game_core::{AdoptOutcome,data::{LoadReport, RecordChange, FieldChange}};
include!("adopted_game.rs");

fn emit(input:[u64;10], kind:u64, changed:bool, known:bool, tick:u64, report:Option<&LoadReport>, data:&LoadReport) {
    for word in input { eprintln!("{word}"); }
    let mut row=[0;11];
    if let Some(r)=data.records.first() {
        row[..6].copy_from_slice(&[r.id,0,r.migrated,r.changed,r.defaulted,r.removed]);
    }
    if let Some(f)=data.fields.first() {
        row[6..].copy_from_slice(&[f.id,f.tag.into(),f.changed,f.defaulted,f.removed]);
    }
    for word in row { eprintln!("{word}"); }
    for word in [kind, changed as u64, known as u64,tick,report.is_some() as u64] {println!("{word}");}
    println!("{}\n{}",report.map_or(0,|x|x.records.len()),report.map_or(0,|x|x.fields.len()));
    for word in row {println!("{}",if report.is_some() {word} else {0});}
}

fn exercise<G:Game>(bytes:&[u8], now:Identity) {
    let head=Sim::inspect(bytes).ok();
    let old=head.as_ref().map(|h|h.identity).unwrap_or_default();
    let accepted=head.is_some() && G::registration().accepts_identity(old,now);
    let load=accepted.then(||Sim::load_reported_with::<G>(bytes,None).ok()).flatten();
    let mut inputs=[head.is_some() as u64,old.logic,old.content,now.logic,now.content,accepted as u64,load.is_some() as u64,0,0,0];
    if let Some((sim,r))=&load {
        inputs[7]=sim.tick().0;
        assert_eq!(r.records.len(),1);
        assert!(r.fields.is_empty());
        inputs[8]=1;
    }
    let data=load.map(|(_,r)|r).unwrap_or_default();
    match Sim::adopt_save::<G>(bytes,now,None) {
        Ok((sim,outcome))=>{
            let kind=if outcome.as_str()=="continued" {5} else {6};
            emit(inputs,kind,old!=now,true,sim.tick().0,outcome.report(),&data);
        }
        Err(e)=>emit(inputs,if e.reason.starts_with("held save identity") {8} else {7},
            e.identity_changed,e.saved_identity.is_some(),0,None,&data),
    }
}

fn main() {
    let mut sim=Sim::new::<Case<60,false>>((),42,OLD).unwrap();
    sim.step(7);
    let bytes=sim.save();
    exercise::<Case<60,false>>(&bytes,OLD);
    exercise::<Case<60,false>>(&bytes,NEW);
    exercise::<Case<60,true>>(&bytes,NEW);
    exercise::<Case<30,true>>(&bytes,NEW);
    exercise::<Case<30,false>>(&bytes,OLD);
    exercise::<Case<60,true>>(&bytes[..12],NEW);
    for i in 0..9 {
        let rec=RecordChange{id:555,migrated:u64::from(i==1),changed:2*u64::from(i==2),
            defaulted:3*u64::from(i==3),removed:4*u64::from(i==4)};
        let field=FieldChange{id:555,tag:28,changed:5*u64::from(i==5),
            defaulted:6*u64::from(i==6),removed:7*u64::from(i==7)};
        let report=LoadReport{records:vec![rec],fields:vec![field]};
        let other=i==8;
        let outcome=if other || report_has_changes(&report) {
            AdoptOutcome::Restored(report.clone())
        } else {AdoptOutcome::Continued};
        let kind=if outcome.as_str()=="continued" {5} else {6};
        emit([1,1,7,1,7,1,1,i+15,3,other as u64],kind,false,true,i+15,outcome.report(),&report);
    }
}
