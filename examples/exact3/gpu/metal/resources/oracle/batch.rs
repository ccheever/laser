use std::cell::Cell;
thread_local! {static TRACE:Cell<u64>=Cell::new(0);}
fn record(code: u64) {
    TRACE.set(TRACE.get() * 8 + code);
}
struct PreparedPipeline {
    descriptor: u32,
}
type PipelineBatch = Vec<(u32, u32, Result<PreparedPipeline, String>)>;
struct Refusal {
    command_index: u32,
    reason: String,
}
struct Counts;
impl Counts {
    fn pipelines_created(&mut self, _: u32) {}
}
struct StagedResources(u32);
impl StagedResources {
    fn insert_pipeline(&mut self, id: u32, _: PreparedPipeline, _: ()) {
        self.0 |= 1 << id;
    }
}
struct PipelineDevice {
    archive: Option<archive::Archive>,
    raw: (),
    count: Counts,
}
mod archive {
    pub enum Archive {
        Loaded(()),
    }
    pub fn pipeline(_: Option<&Archive>, _: &(), d: &u32) -> Result<(), ()> {
        super::record(2);
        if *d != 0 { Err(()) } else { Ok(()) }
    }
}
mod ffi {
    pub fn error_text(_: Option<&()>) -> String {
        "serial".into()
    }
    pub struct Reply(u32);
    impl Reply {
        pub fn recv(self) -> Result<Result<(), String>, ()> {
            super::record(4);
            match self.0 {
                0 => Ok(Ok(())),
                1 => Ok(Err("async".into())),
                _ => Err(()),
            }
        }
    }
    pub fn start_pipeline(_: &(), d: &u32) -> Reply {
        super::record(3);
        Reply(*d)
    }
}
pub fn run() {
    for loaded in [false, true] {
        for n in 0..=3 {
            for bits in 0..1u32 << (2 * n) {
                let mut p = (0..n)
                    .map(|i| {
                        let d = (bits >> (2 * i)) & 3;
                        let prep = if d == 3 {
                            Err("prepare".into())
                        } else {
                            Ok(PreparedPipeline { descriptor: d })
                        };
                        (11 + i, i, prep)
                    })
                    .collect();
                let mut d = PipelineDevice {
                    archive: loaded.then_some(archive::Archive::Loaded(())),
                    raw: (),
                    count: Counts,
                };
                let mut s = StagedResources(0);
                TRACE.set(0);
                let (first, kind) = match d.finish_pipelines(&mut p, &mut s) {
                    Ok(()) => (0, 0),
                    Err(e) => (
                        e.command_index + 1,
                        match e.reason.as_str() {
                            "prepare" => 1,
                            "serial" => 2,
                            "async" => 3,
                            "Metal pipeline completion abandoned" => 4,
                            _ => panic!(),
                        },
                    ),
                };
                println!(
                    "gm_test_batch(loaded: {loaded}, n: {n}, bits: {bits}, first: {first}, kind: {kind}, published: {}, trace: {})",
                    s.0,
                    TRACE.get()
                );
            }
        }
    }
}
