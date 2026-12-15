use super::*;
use laser_style as k;
pub(super) struct ParsedTracks {
    pub(super) tracks: Vec<GridTrackComponent>,
    pub(super) line_names: Vec<Vec<String>>,
}
fn breadth(e: u64, data: &[String], canonical: bool) -> Option<GridTrack> {
    let bits = (e >> 32) as u32;
    let x = f32::from_bits(bits);
    Some(match e as u32 {
        1 => GridTrack::Points(x),
        2 => GridTrack::Percent(x),
        3 => GridTrack::Fr(x),
        4 => GridTrack::Auto,
        5 => GridTrack::MinContent,
        6 => GridTrack::MaxContent,
        7 => GridTrack::Calc(super::super::calc::grid(&data[bits as usize], canonical)?),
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
pub(super) fn tracks(text: &str, canonical: bool) -> Option<ParsedTracks> {
    let input = Input::read(text, &|kind, s| {
        k::ks_grid_token(kind, s.as_bytes()).unwrap()
    });
    let mut events = vec![0; input.tokens.len()];
    let count = k::ks_grid_template(&input.tokens, &mut events).unwrap() as usize;
    let mut it = events[..count].iter().copied();
    if count == 0 || !k::ks_grid_allowed(&events[..count]).unwrap() {
        return None;
    }
    let mut tracks = vec![];
    let mut line_names = vec![vec![]];
    let mut repeat: Option<GridRepeat> = None;
    while let Some(e) = it.next() {
        let value = (e >> 32) as usize;
        match e as u32 {
            11 => {
                let count = match value {
                    65536 => GridRepeatCount::AutoFill,
                    65537 => GridRepeatCount::AutoFit,
                    _ => GridRepeatCount::Count(value as u16),
                };
                repeat = Some(GridRepeat {
                    count,
                    tracks: vec![],
                    line_names: vec![vec![]],
                });
            }
            12 => {
                tracks.push(GridTrackComponent::Repeat(repeat.take().unwrap()));
                line_names.push(vec![]);
            }
            13 => {
                let names = if let Some(r) = &mut repeat {
                    &mut r.line_names
                } else {
                    &mut line_names
                };
                names.last_mut().unwrap().push(input.data[value].clone());
            }
            tag => {
                let item = if tag == 10 {
                    GridTrack::MinMax(
                        min(breadth(it.next().unwrap(), &input.data, canonical)?),
                        max(breadth(it.next().unwrap(), &input.data, canonical)?),
                    )
                } else {
                    breadth(e, &input.data, canonical)?
                };
                if let Some(r) = &mut repeat {
                    r.tracks.push(item);
                    r.line_names.push(vec![]);
                } else {
                    tracks.push(GridTrackComponent::Single(item));
                    line_names.push(vec![])
                }
            }
        }
    }
    Some(ParsedTracks { tracks, line_names })
}
