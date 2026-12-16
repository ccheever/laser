use crate::laser_lane as k;

fn marker_order(p: &Parts) -> (bool, Vec<k::GcxNamed>) {
    let ticks: Vec<_> = p.markers.iter().map(|m| m.tick).collect();
    let mut order = vec![k::GcxNamed::default(); ticks.len()];
    (k::gcx_markers(&ticks, &mut order).unwrap(), order)
}

fn check(p: &Parts) -> Result<(), ClipError> {
    let mut keys = Vec::new();
    let mut names = Vec::new();
    let mut channels = Vec::new();
    for c in &p.channels {
        channels.push(k::GcxChannel {
            start: u32::try_from(names.len()).unwrap(), size: u32::try_from(c.name.len()).unwrap(),
            kind: c.kind as u32, first: u32::try_from(keys.len()).unwrap(), count: u32::try_from(c.keys.len()).unwrap(),
        });
        names.extend_from_slice(c.name.as_bytes());
        for key in &c.keys {
            let (tag, [ox,oy,oz,ow], [ix,iy,iz,iw]) = match key.interp {
                Interp::Step => (0, [0.;4], [0.;4]),
                Interp::Linear => (1, [0.;4], [0.;4]),
                Interp::Cubic {out, into} => (2, out, into),
            };
            let [x,y,z,w] = key.value;
            keys.push(k::GcxKey {tick:key.tick,tag,x,y,z,w,ox,oy,oz,ow,ix,iy,iz,iw});
        }
    }
    let ticks: Vec<_> = p.markers.iter().map(|m| m.tick).collect();
    let r=k::gcx_draft(p.length,&channels,&names,&keys,&ticks,p.root.is_some(),p.root.unwrap_or_default()).unwrap();
    let i=r.channel as usize;
    let j=r.key as usize;
    let why=match r.status {
        0=>return Ok(()),
        802=>no::length(p.length,MAX_LENGTH),
        803=>no::duplicate_channel(p.channels[i].name.clone()),
        804=>no::empty_channel(p.channels[i].name.clone()),
        814=>no::marker(p.markers[j].name.clone(),p.markers[j].tick),
        815=>no::root(),
        code=>{
            let c=&p.channels[i];
            let key=&c.keys[j];
            let why=match code {
                806=>no::key_tick(key.tick),
                807=>no::finite(c.kind.name()),
                808=>no::rotation(),
                809=>no::frame(),
                812|813=>{
                    let Interp::Cubic{out,into}=key.interp else { unreachable!() };
                    let cause=if code==812 {no::cubic_bound(no::Scientific(r.value))}
                        else {no::cubic_rotation(no::Fixed3(r.value),no::Fixed3(r.mid),SHORTEST)};
                    no::cubic(no::four(out),no::four(into),cause)
                }
                _=>unreachable!(),
            };
            no::key(c.name.clone(),j,why)
        }
    };
    Err(ClipError(no::clip(p.name.clone(),why)))
}
