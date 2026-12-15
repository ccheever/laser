// Added only to separate copies of tests in the differential pass.
// Keep unmodified tests for the independent integration pass.
mod harvest {
    use exact_game_host::*;
    use exact_game_hosted::DeviceEvent;
    use std::io::Write;

    pub fn emit(row: std::fmt::Arguments<'_>) {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var("HW_TRACE").unwrap())
            .unwrap();
        writeln!(file, "{} {row}", std::thread::current().name().unwrap()).unwrap();
    }
    fn digest(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf29ce484222325u64, |x, &b| {
            (x ^ u64::from(b)).wrapping_mul(1099511628211)
        })
    }
    pub trait Trace: World<DeviceEvent> {
        fn traced_frame(&mut self, c: FrameClock, f: &mut Frame) -> Result<FrameAnswer, Failed> {
            let answer = self.frame(c, f);
            emit(format_args!(
                "frame {} {} {} {answer:?} {}",
                c.began.0,
                c.target.0,
                c.period,
                digest(&exact_gpu_device::encode(f))
            ));
            answer
        }
        fn traced_admit(&mut self, i: Input<'_, DeviceEvent>) -> Result<(), Refusal> {
            let text = format!("{i:?}");
            let r = self.admit(i);
            emit(format_args!("admit {text} {r:?}"));
            r
        }
        fn traced_state(&mut self, e: Event, t: WallTime) -> Result<(), Refusal> {
            let r = self.state(e, t);
            emit(format_args!("state {e:?} {} {r:?}", t.0));
            r
        }
        fn traced_view(&mut self, v: ViewFacts) -> Result<[u32; 2], Refusal> {
            let r = self.view(v);
            emit(format_args!("view {v:?} {r:?}"));
            r
        }
        fn traced_save(&mut self, t: WallTime) -> Result<Vec<u8>, Refusal> {
            let r = self.save(t);
            emit(format_args!(
                "save {} {:?}",
                t.0,
                r.as_ref().map(|b| (b.len(), digest(b)))
            ));
            r
        }
        fn traced_record(&mut self, s: &mut String) -> Result<RecordAnswer, Refusal> {
            let r = self.record(s);
            emit(format_args!(
                "record {r:?} {} {}",
                s.len(),
                digest(s.as_bytes())
            ));
            r
        }
        fn traced_shaders(
            &mut self,
            f: Format,
            g: u32,
            b: &mut RegisterBundle<'_>,
        ) -> Result<(), Refusal> {
            let r = self.shaders(f, g, b);
            emit(format_args!("shaders {f:?} {g} {r:?}"));
            r
        }
        fn traced_pressure(&mut self, m: Level, t: Level) {
            emit(format_args!("pressure {} {}", m as u32, t as u32));
            self.pressure(m, t)
        }
    }
    impl<T: World<DeviceEvent> + ?Sized> Trace for T {}
}
use harvest::Trace as _;
