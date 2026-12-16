fn curve(e:&exact_motion::Easing)->Vec<f64>{
    use exact_motion::Easing::*;
    let mut row=vec![0.;8];
    let kind=match e{
        Linear=>0,Ease=>1,EaseIn=>2,EaseOut=>3,EaseInOut=>4,
        CubicBezier{x1,y1,x2,y2}=>{row[3..7].copy_from_slice(&[*x1,*y1,*x2,*y2]);5}
        Steps{count,position}=>{row[1]=(*count).into();row[2]=*position as u8 as f64;6}
        PiecewiseLinear(stops)=>{
            row[7]=stops.len() as f64;
            for x in stops{row.extend([x.input,x.output])}
            7
        }
    };
    row[0]=kind as f64;
    row
}
fn transition(t:&exact_motion::Transition)->u64{
    use exact_motion::{TimingFunction,TransitionProperty};
    let property=match t.property{
        TransitionProperty::All=>29,TransitionProperty::BorderColor=>30,
        TransitionProperty::Property(p)=>p as u32
    };
    let mut raw=vec![property as f64,t.duration,t.delay];
    match &t.timing{
        TimingFunction::Easing(e)=>raw.extend(curve(e)),
        TimingFunction::Spring(s)=>raw.extend([8.,0.,0.,s.stiffness,s.damping,s.mass,0.,0.])
    }
    k::ks_rows_timing(false,&raw,&[],&[],&[]).unwrap()
}
fn animation(a:&exact_motion::Animation)->u64{
    let row=[0.,0.,a.duration,a.delay,a.iterations];
    let mut curves=curve(&a.easing);
    let mut frames=Vec::new();
    let mut values=Vec::new();
    for frame in a.keyframes.0.iter(){
        let at=frame.easing.as_ref().map_or(0,|e|{
            let at=curves.len();curves.extend(curve(e));at
        });
        frames.extend([frame.offset,at as f64,values.len() as f64,frame.values.len() as f64,frame.dark.len() as f64]);
        for (p,v) in frame.values.iter().chain(frame.dark.iter()){
            values.extend([*p as u32 as f64,v.x,v.y,v.z,v.w,v.oklab as u8 as f64]);
        }
    }
    k::ks_rows_timing(true,&row,&frames,&values,&curves).unwrap()
}

fn tracks(t:&super::GridTracks)->(Vec<u64>,Vec<u64>){
    use super::{GridTrack as T,GridTrackMin as L,GridTrackMax as H,GridFitContent as F,GridTrackComponent as C};
    let mut events=Vec::new();
    let mut pool=Vec::new();
    let mut calc=|c:&super::Comparison|{
        let first=pool.len();
        let data=c.node().map(super::calc::bridge::flattened).unwrap_or_default();
        pool.push(data.len() as u64);
        pool.extend(data);
        7|((first as u64)<<32)
    };
    let bits=|tag:u64,x:f32|tag|((x.to_bits() as u64)<<32);
    let mut single=|t:&T|{
        let next=match t{
            T::Fr(x)=>bits(3,*x),T::Points(x)=>bits(1,*x),T::Percent(x)=>bits(2,*x),
            T::Auto=>4,T::MinContent=>5,T::MaxContent=>6,T::Calc(c)=>calc(c),
            T::FitContent(F::Points(x))=>bits(8,*x),T::FitContent(F::Percent(x))=>bits(9,*x),
            T::MinMax(lo,hi)=>{
                events.push(match lo{
                    L::Points(x)=>bits(1,*x),L::Percent(x)=>bits(2,*x),L::Calc(c)=>calc(c),
                    L::Auto=>4,L::MinContent=>5,L::MaxContent=>6,
                });
                match hi{
                    H::Points(x)=>bits(1,*x),H::Percent(x)=>bits(2,*x),H::Calc(c)=>calc(c),
                    H::Fr(x)=>bits(3,*x),H::Auto=>4,H::MinContent=>5,H::MaxContent=>6,
                }
            }
        };
        events.push(next);
    };
    for part in t.components(){
        match part{
            C::Single(x)=>single(x),
            C::Repeat(repeat)=>repeat.tracks.iter().for_each(&mut single),
        }
    }
    (events,pool)
}
