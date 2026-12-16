impl AdoptOutcome {
    const fn tag(&self) -> u32 {
        match self {
            Self::Continued => 0,
            Self::Restored(_) => 1,
            Self::Restarted(_) => 2,
        }
    }
    pub fn as_str(&self) -> &'static str {
        // Convert K's bytes to a static reference without retaining a cache.
        let mut bytes = [0; 32];
        let tag = self.tag();
        let n = crate::ks::gc_saves_label(tag, &mut bytes).unwrap();
        match &bytes[..n as usize] {
            b"continued" => "continued",
            b"restored" => "restored",
            b"restarted" => "restarted",
            _ => unreachable!(),
        }
    }
    pub fn refusal(&self) -> Option<&str> {
        if !crate::ks::gc_saves_payload(self.tag(), 2).unwrap() {
            return None;
        }
        let Self::Restarted(s) = self else {
            unreachable!()
        };
        Some(s)
    }
    pub fn report(&self) -> Option<&LoadReport> {
        if !crate::ks::gc_saves_payload(self.tag(), 1).unwrap() {
            return None;
        }
        let Self::Restored(report) = self else {
            unreachable!()
        };
        Some(report)
    }
}

use crate::{Description, ks as k, ks::GcSavesDeclaration};
// DECLARATION_LOAN

impl Sim {
    pub fn adopt_save<G: Game>(
        bytes: &[u8],
        now: Identity,
        content: Option<&crate::Content>,
    ) -> Result<(Sim, AdoptOutcome), AdoptRefusal> {
        let mut origin = k::GcSavesParsed::default();
        let mut candidate = None;
        let mut reason = String::new();
        let (mut saved, mut current, mut records, mut fields) = (vec![], vec![], vec![], vec![]);
        let mut action = 0;
        let mut ok = true;
        loop {
            let old = Identity {logic:origin.logic,content:origin.content};
            let r = k::gc_saves_candidate(
                &origin,
                action,
                ok,
                now.logic,
                now.content,
                &saved,
                &current,
                &records,
                &fields,
            )
            .unwrap();
            action = r.action;
            ok =
                match action {
                    1 => match Sim::inspect_origin(bytes, false) {
                        Ok((h,p)) => {
                            origin = p;
                            saved = wire(&h.description);
                            true
                        }
                        Err(e) => {
                            reason = adoption_reason(&e,action);
                            false
                        }
                    },
                    2 => G::registration().accepts_identity(old, now),
                    3 => match Sim::load_reported_with::<G>(bytes, content) {
                        Ok(result) => {
                            candidate = Some(result);
                            true
                        }
                        Err(e) => {
                            reason = adoption_reason(&e,action);
                            false
                        }
                    },
                    4 | 6 => {
                        if action==4 {current = wire(&Sim::describe::<G>());}
                        let (sim,report)=candidate.take().unwrap();
                        let identity=|id:Identity| k::GcIdentity{logic:id.logic,content:id.content};
                        let live=identity(sim.identity);
                        let (tick,seed)=(sim.world.tick,sim.world.seed);
                        let mut detached=[Some(sim)];
                        records.extend(report.records.iter().flat_map(|x| {
                            [
                                x.id,
                                #[cfg(debug_assertions)]
                                x.visited,
                                #[cfg(not(debug_assertions))]
                                0,
                                x.migrated,
                                x.changed,
                                x.defaulted,
                                x.removed,
                            ]
                        }));
                        fields.extend(report.fields.iter().flat_map(|x| {
                            [x.id, u64::from(x.tag), x.changed, x.defaulted, x.removed]
                        }));
                        let mut changes=vec![0;records.len()+fields.len()];
                        let moved=k::gc_saves_transfer(&origin,identity(now),live,detached.len() as u64,
                            tick,seed,&saved,&current,&records,&fields,&mut changes).unwrap();
                        let sim=detached[usize::try_from(moved.ticket).unwrap()-1].take().unwrap();
                        let outcome=match moved.action {
                            5=>AdoptOutcome::Continued,
                            6=>AdoptOutcome::Restored(super::migration::unpack_changes(
                                changes,moved.records,moved.fields)),
                            _=>unreachable!(),
                        };
                        return Ok((sim,outcome));
                    }
                    7 | 8 => {
                        if action == 8 {
                            let mut text = [0; 256];
                            let n = k::gc_saves_refusal(
                                old.logic,
                                old.content,
                                now.logic,
                                now.content,
                                &mut text,
                            )
                            .unwrap();
                            reason = String::from_utf8(text[..n as usize].to_vec()).unwrap();
                        }
                        return Err(AdoptRefusal {
                            reason,
                            saved_identity: r.known.then_some(old),
                            identity_changed: r.changed,
                        });
                    }
                    _ => unreachable!(),
                };
        }
    }
}

// AdoptRefusal exposes a sentence. Keep the notes backing both parts
// alive through that projection. The Rust DecodeError has no scope path.
fn adoption_reason(error:&LoadError,site:u32)->String {
    use crate::data::refusal::Argument;
    use crate::ks as k;
    use DecodeError::*;
    let mut args=Vec::new();
    let mut data=Vec::new();
    let mut code="";
    let text;
    let (kind,at,why,tag,ty,what)=match error {
        LoadError::Decode(d)=>match d {
            End{at}=>(1,*at,0,0,0,""),
            Invalid{at,what}=>(2,*at,0,0,0,*what),
            UnknownField{ty,tag}=>(3,0,0,*tag,*ty,""),
            MissingField{ty,tag}=>(4,0,0,*tag,*ty,""),
            UnknownVariant{ty,tag}=>(5,0,0,*tag,*ty,""),
            TooLong{capacity,len}=>(6,*capacity,*len,0,0,""),
            Reshaped{ty}=>(7,0,0,0,*ty,""),
        },
        LoadError::Content(f)=>{
            code=f.data.code;
            text=error.to_string();
            for a in &f.data.arguments {
                let (tag,bits,bytes):(u32,u64,&[u8])=match a {
                    Argument::Unsigned(x)=>(1,*x,&[]),
                    Argument::Float(x)=>(2,u64::from(*x),&[]),
                    Argument::Float64(x)=>(7,*x,&[]),
                    Argument::Text(s)=>(3,0,s.as_bytes()),
                    Argument::Owned(s)=>(3,0,s.as_bytes()),
                    Argument::Formats(b)=>(6,0,b),
                    Argument::Signed(x)=>(4,*x as u64,&[]),
                    Argument::Nested(_)=>return text,
                };
                args.push(k::GcSavesDetail{tag,bits,first:save_count(data.len()),size:save_count(bytes.len())});
                data.extend_from_slice(bytes);
            }
            (0,0,0,0,0,text.as_str())
        }
        _=>return error.to_string(),
    };
    let (Ok(at),Ok(why))=(at.try_into(),why.try_into()) else {return error.to_string()};
    let mut notes=vec![0;what.len()+data.len()+args.len()*9+160];
    let f=k::gc_saves_fragment(site,kind,at,why,tag,ty,code.as_bytes(),what.as_bytes(),&[],&args,&data,&mut notes).unwrap();
    assert_eq!((f.status,f.site),(0,site));
    let start=f.text as usize;
    std::str::from_utf8(&notes[start..start+f.size as usize]).unwrap().to_owned()
}
