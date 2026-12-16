use crate::tools_k::ffi;

#[derive(Default)]
pub(crate) struct Sites {
    bytes:Vec<u8>,
    locations:Vec<(At,&'static str)>,
}

fn note(s:&mut Sites, kind:WarningKind, at:At, name:&'static str, detail:&[u8], a:u64,b:u64) {
    let old=s.bytes.len();
    let location=at.to_string();
    loop {
        let n=ffi::gc_tools_note(&mut s.bytes,old.try_into().unwrap(),kind as u32,location.as_bytes(),name.as_bytes(),detail,a,b).unwrap();
        if n!=u32::MAX {
            if n==0 {panic!("attempt to subtract with overflow");}
            s.bytes.truncate(n as _);
            if n as usize>old {s.locations.push((at,name));}
            return;
        }
        let size=s.bytes.len();
        let next=size.saturating_mul(2).clamp(256,u32::MAX as usize);
        assert!(next>size);
        s.bytes.resize(next,0);
    }
}

impl Sim {
    pub fn warnings(&self)->Vec<Warning> {
        let sites=&self.tools.warnings;
        let mut pos=0;
        sites.locations.iter().map(|&(at,name)|{
            let row=ffi::gc_sim_warnings(&sites.bytes,pos).unwrap();
            let kind=[WarningKind::Tie,WarningKind::ResourceWhole,WarningKind::HeldOnly,WarningKind::PresentOutside][row.kind as usize];
            pos=row.end;
            let text=String::from_utf8(sites.bytes[row.text as usize..row.end as usize].to_vec()).unwrap();
            Warning{kind,at,name,count:row.count,text}
        }).collect()
    }
}

pub(crate) fn gather(sim:&mut Sim) {
    let word=|e:crate::Entity|u64::from(e.index)|(u64::from(e.generation)<<32);
    for (at,winner,other,key) in sim.world.store.work().ties() {
        note(&mut sim.tools.warnings,WarningKind::Tie,at,"",key.as_bytes(),word(winner),word(other));
    }
}

pub(crate) fn after_tick(sim:&mut Sim,tick:Tick) {
    let world=&sim.world;
    let tools=&mut sim.tools;
    tools.streaks.resize(world.schema.resources.len(),0);
    for slot in 0..tools.streaks.len() {
        let written=world.resources.marked(slot,tools.began);
        let at=world.resources.written_at(slot);
        if ffi::gc_tools_streak(&mut tools.streaks,slot.try_into().unwrap(),written,at.is_some(),world.resources.is_paged(slot)).unwrap() {
            tools.resource_bytes.clear();
            world.resources.encode(slot,&mut tools.resource_bytes);
            let bytes=tools.resource_bytes.as_bytes().len() as u64;
            if ffi::gc_tools_large(bytes).unwrap() {
                note(&mut tools.warnings,WarningKind::ResourceWhole,at.unwrap(),world.schema.resources[slot].name,&[],tick.0,bytes);
            }
        }
    }
    for (player,action,at) in sim.input.held_only() {
        let mut data=u32::try_from(action.len()).unwrap().to_le_bytes().to_vec();
        data.extend_from_slice(action.as_bytes());
        note(&mut tools.warnings,WarningKind::HeldOnly,at,"",&data,tick.0,player.0.into());
    }
}

pub(crate) fn after_present(sim:&mut Sim,report:&crate::PresentReport) {
    let tick=sim.world.tick();
    if let Some((name,read))=report.outside_read {
        let last=sim.scopes.outside_tick;
        if ffi::gc_tools_outside(last.is_some(),last.map_or(0,|t|t.0),tick.0).unwrap() {
            note(&mut sim.tools.warnings,WarningKind::PresentOutside,std::panic::Location::caller(),name,format!("{read:?}").as_bytes(),0,0);
        }
        sim.scopes.outside_tick=Some(tick);
    }
}
