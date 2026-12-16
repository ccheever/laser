// Stop exactly at build_for, retaining each argument that a wrapper can vary.
mod publication { include!(env!("BINDINGS")); }
struct Build { development: bool, fragment: Option<String> }
mod build_record { pub struct Recording<'a>(pub &'a str); }
#[derive(Clone,Copy)]
enum ColdEntries { Automatic, Full, CompareDeferred }
#[derive(Clone,Copy)]
enum Measure { ExactBrotli, RawOnly }
mod drawing { #[derive(Clone,Copy)] pub enum Transport { Worker, PageTrial } }
type Envelope = (Option<String>, u32, u32, u32);
fn build_for(_: &Build, recording: Option<&build_record::Recording<'_>>, cold: ColdEntries,
             transport: drawing::Transport, measure: Measure, _: &mut ()) -> Envelope {
    (recording.map(|r| r.0.to_owned()), cold as u32, transport as u32, measure as u32)
}
mod stock { use super::*; include!(env!("STOCK_DISPATCH")); }
mod adapter { use super::*; include!(env!("MIXED_DISPATCH")); }

fn main() {
    let mut count=0;
    for development in [false,true] {
        for fragment in [None,Some("root".into())] {
            let o=Build { development, fragment };
            assert_eq!(adapter::build_unmeasured(&o),stock::build_unmeasured(&o));
            assert_eq!(adapter::build_with_page_drawer_for_lab(&o),stock::build_with_page_drawer_for_lab(&o));
            count+=2;
            for c in [ColdEntries::Automatic,ColdEntries::Full,ColdEntries::CompareDeferred] {
                assert_eq!(adapter::build_with_cold_entries(&o,c),stock::build_with_cold_entries(&o,c));
                count+=1;
            }
            let rec=build_record::Recording("recording");
            for r in [None,Some(&rec)] {
                assert_eq!(adapter::build_recorded(&o,r),stock::build_recorded(&o,r));
                count+=1;
                for m in [Measure::ExactBrotli,Measure::RawOnly] {
                    assert_eq!(adapter::build_recorded_with_measure(&o,r,m),stock::build_recorded_with_measure(&o,r,m));
                    count+=1;
                }
            }
        }
    }
    println!("{count}");
}
