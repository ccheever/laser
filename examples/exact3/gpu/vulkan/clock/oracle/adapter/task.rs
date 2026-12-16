use crate::task_owner::host::Session;
pub(crate) struct Task(Session);
// SAFETY: This numeric owner moves along with its worker. It keeps no
// host pointer. All mutations require exclusive access to that worker.
unsafe impl Send for Task {}
impl Task {
    pub(crate) fn new() -> Self {
        let mut s = Session::new(1).unwrap();
        s.create(0).unwrap();
        let mut task = Self(s);
        assert_eq!(task.step(0, 0), 0);
        task
    }
    pub(crate) fn step(&mut self, event: u32, reply: u32) -> u32 {
        self.0.task(0, event, reply).unwrap()
    }
}
pub(crate) fn message(code: u32, detail: &str) -> String {
    let render = |dst: &mut [u8]| {
        crate::clock_bridge::gv_clock_message(code, detail.as_bytes(), dst).unwrap()
    };
    let needed = render(&mut []);
    let mut text = vec![0; usize::try_from(needed).unwrap()];
    assert_eq!(render(&mut text), needed);
    String::from_utf8(text).unwrap()
}
