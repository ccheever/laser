pub struct GridTracks {
    components: Vec<GridTrackComponent>,
    css: String,
    rows: GridRows,
}

#[derive(Default,Debug,Clone,PartialEq)]
struct GridRows {
    head: k::KsGridTable,
    components: Vec<k::KsGridTrackComponent>,
    tracks: Vec<k::KsGridTrack>,
    bounds: Vec<k::KsGridBreadth>,
    fragments: Vec<k::KsGridFragment>,
    lines: Vec<k::KsSpan>,
    names: Vec<k::KsSpan>,
    bytes: Vec<u8>,
}
// Forward the user's typed constructor to the same tape as the parser.
// Borrowed calculation references stay live through the last K read.
#[derive(Default)]
struct Tape {
    events: Vec<u64>,
    spans: Vec<u64>,
    bytes: Vec<u8>,
    flags: Vec<u32>,
    holds: Vec<Option<Comparison>>,
}
fn event(tag: u32, bits: u32) -> u64 {
    tag as u64 | (bits as u64) << 32
}
impl Tape {
    fn payload(&mut self, tag: u32, text: &str, flags: u32, hold: Option<Comparison>) {
        let key = u32::try_from(self.spans.len()).unwrap();
        let start = u32::try_from(self.bytes.len()).unwrap();
        self.spans.push(event(start, u32::try_from(text.len()).unwrap()));
        self.bytes.extend(text.as_bytes());
        self.flags.push(flags);
        self.holds.push(hold);
        self.events.push(event(tag,key));
    }
    fn calculation(&mut self, c:&Comparison) {
        let mut text=String::new();
        c.css(&mut text);
        self.payload(7,&text,u32::from(c.is_length_percentage()) | (u32::from(c.reads_rem())<<1),Some(c.clone()));
    }
    fn push(&mut self, t:&GridTrack) {
        let e=match t {
            GridTrack::Points(x)=>event(1,x.to_bits()),
            GridTrack::Percent(x)=>event(2,x.to_bits()),
            GridTrack::Fr(x)=>event(3,x.to_bits()),
            GridTrack::Auto=>4,
            GridTrack::MinContent=>5,
            GridTrack::MaxContent=>6,
            GridTrack::Calc(c)=>return self.calculation(c),
            GridTrack::FitContent(GridFitContent::Points(x))=>event(8,x.to_bits()),
            GridTrack::FitContent(GridFitContent::Percent(x))=>event(9,x.to_bits()),
            GridTrack::MinMax(lo,hi)=>{
                self.events.push(10);
                self.push(&match lo {
                    GridTrackMin::Points(x)=>GridTrack::Points(*x),
                    GridTrackMin::Percent(x)=>GridTrack::Percent(*x),
                    GridTrackMin::Calc(x)=>GridTrack::Calc(x.clone()),
                    GridTrackMin::Auto=>GridTrack::Auto,
                    GridTrackMin::MinContent=>GridTrack::MinContent,
                    GridTrackMin::MaxContent=>GridTrack::MaxContent,
                });
                return self.push(&match hi {
                    GridTrackMax::Fr(x)=>GridTrack::Fr(*x),
                    GridTrackMax::Points(x)=>GridTrack::Points(*x),
                    GridTrackMax::Percent(x)=>GridTrack::Percent(*x),
                    GridTrackMax::Calc(x)=>GridTrack::Calc(x.clone()),
                    GridTrackMax::Auto=>GridTrack::Auto,
                    GridTrackMax::MinContent=>GridTrack::MinContent,
                    GridTrackMax::MaxContent=>GridTrack::MaxContent,
                });
            }
        };
        self.events.push(e);
    }
    fn publish(self,default:bool)->GridTracks {
        let mut rows=GridRows::default();
        let mut css=Vec::new();
        let fill=|rows:&mut GridRows, css:&mut [u8]| {
            k::ks_grid_store(&self.events,&self.spans,&self.bytes,&self.flags,default,
                &mut rows.components,&mut rows.tracks,&mut rows.bounds,&mut rows.fragments,
                &mut rows.lines,&mut rows.names,css).unwrap()
        };
        let size=fill(&mut rows,&mut css);
        assert_eq!(size.status,1);
        rows.components.resize(size.state.components as usize,Default::default());
        rows.tracks.resize(size.tracks as usize,Default::default());
        rows.bounds.resize(size.breadths as usize,Default::default());
        rows.fragments.resize(size.repeats as usize,Default::default());
        rows.lines.resize(size.lines as usize,Default::default());
        rows.names.resize(size.names as usize,Default::default());
        css.resize(size.state.css as usize,0);
        rows.head=fill(&mut rows,&mut css);
        assert_eq!(rows.head.status,0);
        rows.bytes=self.bytes;
        let components=rows.components.iter().map(|c| rows.component(*c,&self.holds)).collect();
        GridTracks{components,css:String::from_utf8(css).unwrap(),rows}
    }
}
impl GridRows {
    fn names(&self,first:u32,n:u32)->Vec<Vec<String>> {
        self.lines[first as usize..][..n as usize].iter().map(|line| {
            self.names[line.first as usize..][..line.count as usize].iter().map(|s| {
                let name=&self.bytes[s.first as usize..][..s.count as usize];
                std::str::from_utf8(name).unwrap().to_owned()
            }).collect()
        }).collect()
    }
    fn track(&self,r:k::KsGridTrack,holds:&[Option<Comparison>])->GridTrack {
        let calc=|key:u32| holds[key as usize].as_ref().unwrap().clone();
        let x=f32::from_bits(r.valueBits);
        match r.tag {
            0=>GridTrack::Fr(x),
            1=>GridTrack::Points(x),
            2=>GridTrack::Percent(x),
            3=>GridTrack::Calc(calc(r.comparison)),
            4=>GridTrack::Auto,
            5=>GridTrack::MinContent,
            6=>GridTrack::MaxContent,
            7=>GridTrack::FitContent(match r.maximum {
                0=>GridFitContent::Points(x),1=>GridFitContent::Percent(x),_=>unreachable!()
            }),
            8=>{
                let a=self.bounds[r.minimum as usize];
                let b=self.bounds[r.maximum as usize];
                GridTrack::MinMax(match a.tag {
                    0=>GridTrackMin::Points(f32::from_bits(a.valueBits)),
                    1=>GridTrackMin::Percent(f32::from_bits(a.valueBits)),
                    2=>GridTrackMin::Calc(calc(a.comparison)),
                    3=>GridTrackMin::Auto,4=>GridTrackMin::MinContent,5=>GridTrackMin::MaxContent,
                    _=>unreachable!()
                },match b.tag {
                    0=>GridTrackMax::Fr(f32::from_bits(b.valueBits)),
                    1=>GridTrackMax::Points(f32::from_bits(b.valueBits)),
                    2=>GridTrackMax::Percent(f32::from_bits(b.valueBits)),
                    3=>GridTrackMax::Calc(calc(b.comparison)),
                    4=>GridTrackMax::Auto,5=>GridTrackMax::MinContent,6=>GridTrackMax::MaxContent,
                    _=>unreachable!()
                })
            }
            _=>unreachable!()
        }
    }
    fn component(&self,c:k::KsGridTrackComponent,holds:&[Option<Comparison>])->GridTrackComponent {
        match c.tag {
            0=>GridTrackComponent::Single(self.track(self.tracks[c.payload as usize],holds)),
            1=>{
                let f=self.fragments[c.payload as usize];
                let count=match f.count.tag{
                    0=>GridRepeatCount::Count(f.count.amount as u16),
                    1=>GridRepeatCount::AutoFill,
                    2=>GridRepeatCount::AutoFit,
                    _=>unreachable!()
                };
                let list=&self.tracks[f.row.tracks as usize..][..f.width as usize];
                GridTrackComponent::Repeat(GridRepeat{count,
                    tracks:list.iter().map(|r|self.track(*r,holds)).collect(),
                    line_names:self.names(f.row.lineNames,f.width+1)})
            }
            _=>unreachable!()
        }
    }
}
impl Default for GridTracks {
    fn default()->Self {Tape::default().publish(true)}
}
impl GridTracks {
    pub fn from_tracks(tracks:Vec<GridTrack>)->Self {
        let mut tape=Tape::default();
        for t in &tracks {tape.push(t);}
        tape.publish(false)
    }
    pub fn parse(text:&str)->Option<Self>{Self::check(text,false)}
    pub fn parse_wire(text:&str)->Option<Self>{Self::check(text,true)}
    fn check(text:&str,canonical:bool)->Option<Self>{
        if code(text,2)==1 {return Some(Self::default());}
        parse::tracks(text,canonical)
    }
    pub fn css(&self)->&str {&self.css}
    pub fn storage_len(&self)->usize {self.rows.head.storage as usize}
    pub fn is_finite(&self)->bool {self.rows.head.state.finite!=0}
    pub fn is_valid(&self)->bool {self.rows.head.state.valid!=0}
    pub fn reads_rem(&self)->bool {k::ks_grid_root_reader(self.rows.head.rem).unwrap()}
    pub fn equal(count:usize)->Self {
        let mut tape=Tape::default();
        let n=k::ks_grid_tracks_equal(count as u64,&mut []).unwrap() as usize;
        tape.events.resize(n,0);
        assert_eq!(k::ks_grid_tracks_equal(count as u64,&mut tape.events).unwrap() as usize,n);
        tape.publish(false)
    }
    pub fn components(&self)->&[GridTrackComponent] {&self.components}
    pub fn line_names(&self)->Vec<Vec<String>> {self.rows.names(0,self.rows.head.state.lineNames)}
}
