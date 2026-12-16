// Forward the user's typed constructor to the same tape as the parser.
// Borrowed calculation references stay live through the last K read.
#[derive(Default)]
struct Tape {
    events: Vec<u64>,
    spans: Vec<u64>,
    bytes: Vec<u8>,
    flags: Vec<u32>,
}
fn event(tag: u32, bits: u32) -> u64 {
    tag as u64 | (bits as u64) << 32
}
impl Tape {
    fn payload(&mut self, tag: u32, text: &str, flags: u32) {
        let key = u32::try_from(self.spans.len()).unwrap();
        let start = u32::try_from(self.bytes.len()).unwrap();
        self.spans.push(event(start, u32::try_from(text.len()).unwrap()));
        self.bytes.extend(text.as_bytes());
        self.flags.push(flags);
        self.events.push(event(tag,key));
    }
    fn calculation(&mut self, c:&Comparison) {
        let mut text=String::new();
        c.css(&mut text);
        self.payload(7,&text,u32::from(c.is_length_percentage()) | (u32::from(c.reads_rem())<<1));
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
    fn finish(&self)->(String,u64) {
        let info=k::ks_grid_tracks_from_tracks(&self.events,&self.flags).unwrap();
        let text=css(|dst| k::ks_grid_tracks_css(&self.events,&self.spans,&self.bytes,dst).unwrap());
        (text,info)
    }
}
impl Default for GridTracks {
    fn default()->Self {
        let (css,info)=Tape::default().finish();
        Self{components:vec![],line_names:vec![],css,info}
    }
}
impl GridTracks {
    pub fn from_tracks(tracks: Vec<GridTrack>)->Self {
        let mut tape=Tape::default();
        for t in &tracks { tape.push(t); }
        Self::project(tracks,tape)
    }
    fn project(tracks:Vec<GridTrack>, tape:Tape)->Self {
        let (css,info)=tape.finish();
        Self {
            css,info,line_names:vec![vec![];tracks.len()+1],
            components:tracks.into_iter().map(GridTrackComponent::Single).collect(),
        }
    }
    pub fn parse(text:&str)->Option<Self>{Self::check(text,false)}
    pub fn parse_wire(text:&str)->Option<Self>{Self::check(text,true)}
    fn check(text:&str,canonical:bool)->Option<Self>{
        if code(text,2)==1 {return Some(Self::default());}
        parse::tracks(text,canonical)
    }
    pub fn css(&self)->&str {&self.css}
    pub fn storage_len(&self)->usize {(self.info>>32) as usize}
    pub fn is_finite(&self)->bool {self.info&1!=0}
    pub fn is_valid(&self)->bool {self.info&2!=0}
    pub fn reads_rem(&self)->bool {self.info&4!=0}
    pub fn equal(count:usize)->Self {
        let mut tape=Tape::default();
        let mut n=k::ks_grid_tracks_equal(count as u64,&mut []).unwrap() as usize;
        tape.events.resize(n,0);
        n=k::ks_grid_tracks_equal(count as u64,&mut tape.events).unwrap() as usize;
        assert_eq!(n,tape.events.len());
        let tracks=tape.events.iter().map(|e| GridTrack::Fr(f32::from_bits((e>>32) as u32))).collect();
        Self::project(tracks,tape)
    }
    pub fn components(&self)->&[GridTrackComponent] {&self.components}
    pub fn line_names(&self)->Vec<Vec<String>> {self.line_names.clone()}
}
