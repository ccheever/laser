// Compile the original private context verbatim with inert, distinct payload IDs.
// The separate public tests link contract_lower with its actual payload types.
#[allow(dead_code)]
#[path = "cx.rs"]
mod cx;
mod icons { pub type Resolved=u32; pub type Target=u32; }
mod native_typed { pub type DeclaredView=u32; }
mod params { pub type ParamToken=u32; }
mod theme {
    pub mod retained { pub type DesignScan=u32; }
    pub mod rows { pub type Left=u32; pub type Row=u32; }
}
mod var_tokens { pub type Noted=u32; }
extern crate self as exact_forma;
pub type Retention=u32;
pub type Kind=u32;

fn context() {
    use cx::{LowerCx, LowerOptions, StopMode::*};
    for stop in [None, Some(RetentionOnly), Some(BeforeView), Some(FirstRefusal)] {
        for keep in [false,true] {
            for observe in [false,true] {
                let scan=keep.then_some(16);
                let mut c=LowerCx::from_options(LowerOptions {
                    stop, keep_design_scan:keep, observe_icon_paths:observe,
                    declared_views:[("a".into(), 17)].into(), offered_design_scan:scan,
                });
                let stops = c.stops_at_retention() as u32 | ((c.stops_at_refusal() as u32)<<1)
                            | ((c.stops_before_view() as u32)<<2);
                println!("cx\t{}\t{keep}\t{observe}\t{}\t{}\t{}\t{}\t{}\t{}\t{stops}",
                    stop.map_or(u32::MAX, |s| s as u32), scan.unwrap_or(u32::MAX),
                    c.declared_views["a"], c.stop.map_or(u32::MAX, |s| s as u32),
                    c.keep_design_scan as u32, c.design_scan.unwrap_or(u32::MAX),
                    c.icon_paths.as_ref().map_or(u32::MAX, |_| 0));
                if let Some(paths)=&mut c.icon_paths {paths.push("11".into());}
                c.retention=Some(12);
                c.candidates.push(("13".into(),true));
                c.rows.push(14);
                c.left=15;
                for _ in 0..2 {
                    let before=[c.icon_paths.as_ref().map_or(u32::MAX, |_| 11),
                        c.retention.unwrap_or(u32::MAX), if c.candidates.is_empty(){0}else{13},
                        c.rows.first().copied().unwrap_or(0), c.left, c.design_scan.unwrap_or(u32::MAX)];
                    let cap=c.take_capture();
                    let after=[cap.icon_paths.first().map_or(0, |p| p.to_str().unwrap().parse().unwrap()),
                        cap.retention.unwrap_or(u32::MAX),
                        cap.synthetic_candidates.first().map_or(0, |v| v.0.parse().unwrap()),
                        cap.rows.first().copied().unwrap_or(0), cap.left,cap.design_scan.unwrap_or(u32::MAX)];
                    println!("drain\t{}", before.into_iter().chain(after).map(|x|x.to_string()).collect::<Vec<_>>().join("\t"));
                }
            }
        }
    }
}
