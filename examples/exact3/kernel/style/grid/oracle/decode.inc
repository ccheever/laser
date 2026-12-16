use super::*;
use laser_style as k;
fn breadth(e: u64, data: &GridRead, canonical: bool, tape: &mut Tape) -> Option<GridTrack> {
    let bits = (e >> 32) as u32;
    let x = f32::from_bits(bits);
    if e as u32 !=7 {tape.events.push(e);}
    Some(match e as u32 {
        1 => GridTrack::Points(x),
        2 => GridTrack::Percent(x),
        3 => GridTrack::Fr(x),
        4 => GridTrack::Auto,
        5 => GridTrack::MinContent,
        6 => GridTrack::MaxContent,
        7 => {
            let c=super::super::calc::grid_projection(&data.calculation(bits as usize, canonical)?);
            tape.calculation(&c);
            GridTrack::Calc(c)
        },
        8 => GridTrack::FitContent(GridFitContent::Points(x)),
        9 => GridTrack::FitContent(GridFitContent::Percent(x)),
        _ => unreachable!(),
    })
}
fn min(n: GridTrack) -> GridTrackMin {
    match n {
        GridTrack::Points(x) => GridTrackMin::Points(x),
        GridTrack::Percent(x) => GridTrackMin::Percent(x),
        GridTrack::Calc(x) => GridTrackMin::Calc(x),
        GridTrack::Auto => GridTrackMin::Auto,
        GridTrack::MinContent => GridTrackMin::MinContent,
        GridTrack::MaxContent => GridTrackMin::MaxContent,
        _ => unreachable!(),
    }
}
fn max(n: GridTrack) -> GridTrackMax {
    match n {
        GridTrack::Points(x) => GridTrackMax::Points(x),
        GridTrack::Percent(x) => GridTrackMax::Percent(x),
        GridTrack::Fr(x) => GridTrackMax::Fr(x),
        GridTrack::Calc(x) => GridTrackMax::Calc(x),
        GridTrack::Auto => GridTrackMax::Auto,
        GridTrack::MinContent => GridTrackMax::MinContent,
        GridTrack::MaxContent => GridTrackMax::MaxContent,
        _ => unreachable!(),
    }
}
pub(super) fn tracks(text: &str, canonical: bool) -> Option<GridTracks> {
    let input = GridRead::parse(text)?;
    let mut it = input.events.iter().copied();
    let mut tape=Tape::default();
    let count=input.shape[0] as u32 as usize;
    let mut tracks = Vec::with_capacity(count);
    let mut line_names = vec![vec![]; count+1];
    let mut repeat: Option<GridRepeat> = None;
    while let Some(e) = it.next() {
        let slot=(input.shape[input.events.len()-it.len()-1]>>32) as usize;
        let value = (e >> 32) as usize;
        match e as u32 {
            11 => {
                tape.events.push(e);
                let count = match value {
                    65536 => GridRepeatCount::AutoFill,
                    65537 => GridRepeatCount::AutoFit,
                    _ => GridRepeatCount::Count(value as u16),
                };
                repeat = Some(GridRepeat {
                    count,
                    tracks: Vec::with_capacity(slot),
                    line_names: vec![vec![];slot+1],
                });
            }
            12 => {
                tape.events.push(e);
                tracks.push(GridTrackComponent::Repeat(repeat.take().unwrap()));

            }
            13 => {
                tape.payload(13,input.text(value),0);
                let names = if let Some(r) = &mut repeat {
                    &mut r.line_names
                } else {
                    &mut line_names
                };
                names[slot].push(input.text(value).to_owned());
            }
            tag => {
                let item = if tag == 10 {
                    tape.events.push(e);
                    GridTrack::MinMax(
                        min(breadth(it.next().unwrap(), &input, canonical, &mut tape)?),
                        max(breadth(it.next().unwrap(), &input, canonical, &mut tape)?),
                    )
                } else {
                    breadth(e, &input, canonical, &mut tape)?
                };
                if let Some(r) = &mut repeat {
                    r.tracks.push(item);

                } else {
                    tracks.push(GridTrackComponent::Single(item));

                }
            }
        }
    }
    let (css,info)=tape.finish();
    let value=GridTracks{components:tracks,line_names,css,info};
    value.is_valid().then_some(value)
}
