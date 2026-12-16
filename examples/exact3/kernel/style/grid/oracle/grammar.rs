include!("grid_reference.inc");
use laser_style as k;
include!("grid_admit.inc");
struct Gen(u64);
impl Gen {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize % n
    }
    fn word(&mut self, s: &[&'static str]) -> &'static str {
        s[self.roll(s.len())]
    }
    fn gap(&mut self) -> &'static str {
        self.word(&["", " ", "\r\n", "/**/", "/*foo*/", "\u{c}", "\t"])
    }
    fn part(&mut self) -> String {
        let a = self.word(&[
            "auto",
            "SPar",
            "span",
            "xxxxx",
            "rail",
            "a-",
            "初",
            "_",
            "2.1",
            "",
            r"\31 x",
            r"\41 uto",
            "--",
            "\\",
            "\x00",
            "revert-layer",
            "inherit",
            "-",
            "-0",
            "0",
            "1",
            "-2",
            "10000",
            "-10000",
            "10001",
            "-10001",
            "1e4",
            "3px",
            "2.0",
        ]);
        let b = self.word(&[
            "", "x", "span", "2", "-3", "+2", "", "", "auto", "rail", "--u",
        ]);
        format!("{}{}{}{}{}", self.gap(), a, self.gap(), b, self.gap())
    }
}
fn main() {
    css_inputs();
    let mut g = Gen(8868759);
    let mut yes = [0usize; 7];
    let n = 1_000_000;
    for i in 0..n {
        wire_case(i);
        typed_case(i);
        template(&mut g, i, &mut yes[5..]);
        let mut s = match i % 5 {
            0 => format!(
                "{}{}{}",
                g.part(),
                g.word(&["/", "/", "/*/", " / ", "", "/**/"]),
                g.part()
            ),
            1 => format!(
                "{}{}{}",
                g.word(&[
                    "row",
                    "COLUMN",
                    "dense",
                    "first",
                    "safe",
                    "unsafe",
                    "none",
                    "start",
                    "normal",
                    "flex-start",
                    "right",
                    "center",
                    "baseline"
                ]),
                g.gap(),
                g.word(&["", "dense", "row", "baseline", "self-end", "right", "column", "", ""])
            ),
            2 => format!(
                "\\{:x}{}{}",
                g.roll(0x120000),
                g.gap(),
                g.word(&["rail", "foo", "auto", "span", " / 1", ""])
            ),
            _ => g.part(),
        }
        .into_bytes();
        if i % 4 == 0 {
            s.insert(g.roll(s.len() + 1), (i / 4) as u8)
        }
        if i % 11 == 0 {
            s.truncate(g.roll(s.len() + 1))
        }
        if i % 65536 == 0 {
            s = vec![b'a'; 16384]
        }
        let text = std::str::from_utf8(&s).ok();
        let expected = text.and_then(GridPlacement::parse);
        let mut tmp = vec![0; s.len() * 3 + 3];
        let mut pair = [0; 8];
        let accepted = k::ks_grid_placement(&s, &mut tmp, &mut pair)
            .unwrap_or_else(|e| panic!("{i} {s:?} {e:?}"));
        assert_eq!(
            accepted,
            expected.is_some(),
            "placement {i} {s:?} {text:?} {expected:?}"
        );
        let mut dst = vec![0; tmp.len() * 4 + 48];
        if let Some(value) = expected {
            yes[0] += 1;
            for (at, edge) in [(0, &value.start), (4, &value.end)] {
                let (kind, number, name) = line(edge);
                assert_eq!(
                    (kind, number),
                    (pair[at], pair[at + 1]),
                    "line {i} {text:?}"
                );
                let p = pair[at + 2] as usize;
                assert_eq!(
                    name.as_bytes(),
                    &tmp[p..p + pair[at + 3] as usize],
                    "name {i} {text:?}"
                )
            }
            let (a, x, first) = line(&value.start);
            let (b, y, last) = line(&value.end);
            let size = k::ks_grid_css(a, x, b, y, first.as_bytes(), last.as_bytes(), &mut dst)
                .unwrap() as usize;
            assert_eq!(&dst[..size], value.css().as_bytes(), "css {i} {text:?}");
        }
        let words = text.map(ks_words).unwrap_or_default();
        for mode in 0..3 {
            let got = k::ks_grid_words(&s, mode as u32, &mut tmp).unwrap();
            assert_eq!(got, words[mode], "words {i} {mode} {s:?} {text:?}");
            yes[mode + 1] += usize::from(got != 0);
        }
        let (ok, encoded) = text.map(ks_ident).unwrap_or_default();
        assert_eq!(ok, k::ks_grid_ident(&s).unwrap(), "ident {i} {s:?}");
        if text.is_some() {
            let len = k::ks_grid_identifier(&s, &mut dst).unwrap() as usize;
            assert_eq!(encoded.as_bytes(), &dst[..len], "escape {i} {s:?}");
        }
        yes[4] += usize::from(ok);
    }
    println!("{n} {yes:?}");
    let mut tested=0;
    let mut different=0;
    let mut worst=0;
    let mut powers = vec![];
    for exp in -400..=400 {
        let reference=libm::pow(10.,exp as f64);
        powers.push(reference.to_bits());
        let native=std::hint::black_box(10f64).powf(exp as f64);
        let ulps=native.to_bits().abs_diff(reference.to_bits());
        tested+=1;
        different+=usize::from(ulps!=0);
        worst=worst.max(ulps);
        let token=format!("1e{exp}px");
        let observed=GridRead::parse(&token).map(|v|v.events[0]);
        let expected=(reference as f32).is_finite().then_some(marker(1,(reference as f32).to_bits()));
        assert_eq!(observed,expected,"{token}");
    }
    println!("{tested} {different} {worst}");
    println!("{powers:?}");
}
fn template(g: &mut Gen, i: usize, counts: &mut [usize]) {
    let size = |g: &mut Gen| {
        g.word(&[
            "",
            "0",
            "-0fr",
            "1fr",
            "-1fr",
            "-0px",
            "21px",
            "43%",
            "3PX",
            "1e2%",
            "12",
            "calc(2px + 33%)",
            "3rem",
            "var(--a)",
            "max(1px, 3rem)",
            "NaN",
            "auto",
            "min-content",
            "max-content",
            "1e999px",
            "min(20%,2vw)",
        ])
    };
    let names = |g: &mut Gen| {
        g.word(&[
            "",
            "[]",
            "[rail]",
            "[auto]",
            "[a b]",
            "[min-content]",
            "/**/",
            "\n",
            r"[\31 a]",
        ])
    };
    let a = size(g);
    let b = size(g);
    let t = match g.roll(6) {
        0 => format!("minmax({a},{b})"),
        1 => format!("fit-content({a})"),
        2 => format!("{a} {b}"),
        _ => a.into(),
    };
    let mut s = format!("{}{}{}", names(g), t, names(g));
    if i % 2 == 0 {
        let count = g.word(&[
            "auto-fill",
            "auto-fit",
            "0",
            "1",
            "3",
            "10000",
            "10001",
            "65535",
            "65536",
            "-1",
            "1e3",
            "2.2",
            "",
        ]);
        s = format!("repeat({count}, {s})")
    }
    if i % 4 == 1 {
        s = format!("{s} repeat(auto-fit, {b})")
    }
    if i % 7 == 0 {
        s.truncate(g.roll(s.len() + 1))
    }
    if i % 9 == 0 {
        s.insert(g.roll(s.len() + 1), char::from((i / 9) as u8))
    }
    if i % 65536 == 0 {
        s = format!("repeat(1, {})", "1px ".repeat(65536))
    }
    let input = GridRead::parse(&s);
    for canonical in [false, true] {
        let reference = if canonical {
            GridTracks::parse_wire(&s)
        } else {
            GridTracks::parse(&s)
        };
        let stock=reference.as_ref().map(expected);
        let mut flags=vec![];
        let mut actual = None;
        if let Some(input) = &input {
            actual = input.events
                .iter()
                .map(|&e| {
                    let index = (e >> 32) as usize;
                    match e as u32 {
                        7 => {
                            let tree = input.calculation(index, canonical)?;
                            let deps=k::ks_calc_dependencies(&tree).unwrap();
                            flags.push(1|(deps&2));
                            let mut frames = vec![0; tree.len()/2+1];
                            let mut css = vec![0; 128];
                            let n = k::ks_comparison_css(&tree, &mut frames, &mut css).unwrap() as usize;
                            if n>css.len() {
                                css.resize(n,0);
                                assert_eq!(n,k::ks_comparison_css(&tree,&mut frames,&mut css).unwrap() as usize);
                            }
                            Some((7, String::from_utf8(css[..n].to_vec()).unwrap()))
                        },
                        13 => Some((13, input.text(index).to_owned())),
                        _ => Some((e, String::new())),
                    }
                })
                .collect::<Option<Vec<_>>>()
        } else if k::ks_grid_words(s.as_bytes(), 2, &mut vec![0;3*s.len()+3]).unwrap() == 1 {
            actual = Some(vec![])
        }
        assert_eq!(
            stock, actual,
            "tracks {i} canonical {canonical} {s:?} events {:?}",
            input.as_ref().map(|x| &x.events)
        );
        if let (Some(value),Some(items))=(&reference,&actual) {
            let mut spans=vec![];
            let mut data=vec![];
            let mut events=vec![];
            let mut masks=vec![];
            let mut calc=flags.into_iter();
            for (tag,text) in items {
                if matches!(*tag,7|13) {
                    events.push(marker(*tag as u32,spans.len() as u32));
                    spans.push(marker(data.len() as u32,text.len() as u32));
                    masks.push(if *tag==7 {calc.next().unwrap()} else {0});
                    data.extend(text.as_bytes());
                } else { events.push(*tag) }
            }
            let info=k::ks_grid_tracks_from_tracks(&events,&masks).unwrap();
            assert_eq!(info>>32,value.storage_len() as u64,"storage {i} {s:?}");
            assert_eq!(info as u32,3|((value.reads_rem() as u32)<<2),"flags {i} {s:?}");
            let mut dst=vec![0;value.css().len()];
            let n=k::ks_grid_tracks_css(&events,&spans,&data,&mut dst).unwrap();
            assert_eq!(n,dst.len() as u64,"size {i} {s:?}");
            assert_eq!(dst,value.css().as_bytes(),"css {i} {s:?}");
        }
        counts[usize::from(canonical)] += usize::from(stock.is_some());
    }
}

// Generate field framing independently of the grid grammar so the
// cursor and every public wire error can be compared before admission.
fn wire_case(i:usize){
    use exact_kernel_style::{wire::codec::{Reader,Writer},error::DecodeError,
        generated::{StyleProps,StyleMask,StyleId},style::decode_grid_rows};
    let id=[StyleId::GridAutoFlow,StyleId::GridTemplateColumns,StyleId::GridTemplateRows,
        StyleId::GridColumn,StyleId::GridRow,StyleId::JustifyItems][i%6];
    let mask=StyleMask::of(id);
    let ordinal=(i/6) as u8;
    let mut w=Writer::new();
    let text=if (id as u32)<=38 {"[x] 2fr"} else {"2 / 4"};
    let scalar=matches!(id,StyleId::GridAutoFlow|StyleId::JustifyItems);
    let valid=ordinal%if id==StyleId::GridAutoFlow{5}else{30};
    if scalar {w.u8(valid)} else {w.string(text)}
    let mut data=w.into_vec();
    let mut bytes=[0;32];
    let f=k::ks_grid_write_field(mask.words[0],0,valid as u32,text.as_bytes(),&mut bytes).unwrap();
    assert_eq!((f.status,&bytes[..f.consumed as usize]),(0,&data[..]),"encode {i} {id:?}");
    if scalar {
        if (i/1536)%4==0 {data.clear()} else {data[0]=ordinal}
    }else{
        match (i/6)%8 {
            0=>data.truncate((i/48)%data.len()),
            1=>data[4]=255,
            2=>data[..4].copy_from_slice(&16777217u32.to_le_bytes()),
            3=>data[..4].copy_from_slice(&16777216u32.to_le_bytes()),
            4=>data.truncate(4),
            5=>data.truncate(3),
            _=>{}
        }
    }
    let mut r=Reader::new(&data);
    let result=decode_grid_rows(&mut StyleProps::default(),mask,&mut r);
    let actual=k::ks_grid_read_field(mask.words[0],0,&data).unwrap();
    let (status,value)=match result {
        Ok(()) if scalar=>(0,ordinal as u32),
        Ok(())=>(if id as u32<=38 {5}else{6},text.len() as u32),
        Err(DecodeError::Truncated{needed,available})=>{
            assert_eq!(available,data.len()-r.position()); (1,needed as u32)
        }
        Err(DecodeError::InvalidUtf8)=>(3,0),
        Err(DecodeError::StringTooLong(n))=>(2,n),
        Err(DecodeError::UnknownEnumValue{value,..})=>(4,value as u32),
        Err(error)=>panic!("wire {i} {id:?} {data:?} {error:?}")
    };
    assert_eq!((actual.id,actual.status,actual.value,actual.consumed),
        (id as u32,status,value,r.position() as u32),"field {i} {id:?} {data:?}");
}

fn typed_case(i:usize){
    let edge=[0u32,0x80000000,1,0x80000001,0x7f800000,0xff800000,0x7fc00001,0x7f7fffff];
    let bits=if i<edge.len(){edge[i]}else{(i as u32).wrapping_mul(2654435761)};
    let x=f32::from_bits(bits);
    let count=if i<edge.len(){10}else{1};
    for j in 0..count{
        let (value,events)=match (i+j)%10 {
            0=>(T::Points(x),vec![marker(1,bits)]),
            1=>(T::Percent(x),vec![marker(2,bits)]),
            2=>(T::Fr(x),vec![marker(3,bits)]),
            3=>(T::FitContent(Fit::Points(x)),vec![marker(8,bits)]),
            4=>(T::FitContent(Fit::Percent(x)),vec![marker(9,bits)]),
            5=>(T::MinMax(Lo::Points(x),Hi::Auto),vec![10,marker(1,bits),4]),
            6=>(T::MinMax(Lo::Percent(x),Hi::Auto),vec![10,marker(2,bits),4]),
            7=>(T::MinMax(Lo::Auto,Hi::Fr(x)),vec![10,4,marker(3,bits)]),
            8=>(T::MinMax(Lo::Auto,Hi::Percent(x)),vec![10,4,marker(2,bits)]),
            _=>(T::MinMax(Lo::Auto,Hi::Points(x)),vec![10,4,marker(1,bits)]),
        };
        let expected=GridTracks::from_tracks(vec![value]);
        let mut tracks=[k::KsGridTrack::default()];
        let mut pair=[k::KsGridBreadth::default();2];
        let mut css=[0;128];
        let result=k::ks_grid_store(&events,&[],&[],&[],false,&mut [Default::default()],&mut tracks,
            &mut pair,&mut [],&mut [Default::default();2],&mut [],&mut css).unwrap();
        assert_eq!(result.status,0,"typed {events:?}");
        let observed=if events.len()==1{tracks[0].valueBits}else{pair[usize::from(events[1]==4)].valueBits};
        assert_eq!(observed,bits,"typed {events:?}");
        assert_eq!((result.state.finite,result.state.valid,&css[..result.state.css as usize]),
                   (expected.is_finite() as u32,expected.is_valid() as u32,expected.css().as_bytes()),"typed {events:?}");
    }
}

fn css_inputs() {
    let edges=[0u64,1,0x8000000000000000,0x8000000000000001,0x7ff0000000000000,
        0xfff0000000000000,0x7ff8000000000001,0x7fefffffffffffff,0x3ff0000000000000];
    for bits in edges {
        for tag in [0,2] {
            let value=k::KsStyleValue{tag,bits,..Default::default()};
            let mut buf=[0;400];
            let n=k::ks_grid_input(37,&value,&[],&mut buf).unwrap();
            let s=exact_num::Shortest(f64::from_bits(bits)).to_string()+if tag==2{"%"}else{""};
            assert_eq!(&buf[..n as usize],s.as_bytes(),"dynamic {bits:x} {tag}");
        }
    }
    for bits in [0u32,0x80000000,1,0x80000001,0x7f800000,0xff800000,0x7fc00001] {
        for (x,y) in [(bits,0),(0,bits)] {
            let value=k::KsStyleValue{tag:4,xBits:x,yBits:y,..Default::default()};
            assert_eq!(k::ks_grid_input(37,&value,&[],&mut []).unwrap(),u64::MAX);
        }
    }
    use exact_kernel_style::wire::codec::{Reader,Writer};
    for n in [16777216,16777217] {
        let s="x".repeat(n);
        let mut w=Writer::new();
        w.string(&s);
        let buf=w.into_vec();
        let mut bytes=vec![0;16777220];
        let step=k::ks_grid_write_field(1<<37,37,0,s.as_bytes(),&mut bytes).unwrap();
        let mut out=bytes[..step.consumed as usize].to_vec();
        if step.status==8 {out.extend_from_slice(&s.as_bytes()[..step.value as usize]);}
        assert!(out==buf,"large write {n}");
        let mut r=Reader::new(&buf);
        let parsed=r.string();
        let field=k::ks_grid_read_field(1<<37,37,&buf).unwrap();
        assert_eq!((field.status,field.consumed,field.value),(if parsed.is_ok(){5}else{2},r.position() as u32,n as u32));
    }
}
