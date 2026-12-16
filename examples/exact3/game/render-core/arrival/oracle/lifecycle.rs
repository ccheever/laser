// Include the real look, view and game setup from the shelf harness.
include!("stage.rs");
use std::cell::RefCell;
use std::panic::{catch_unwind, AssertUnwindSafe};

type Trace = Rc<RefCell<Vec<u32>>>;
struct Capture(u32, Trace);
impl Capture {
    fn poll(&self) {
        self.1.borrow_mut().push(100 + self.0);
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        self.1.borrow_mut().push(200 + self.0);
    }
}
struct Requeue {
    log: Trace,
    keys: [Rc<()>; 3],
    ready: Rc<Cell<bool>>,
    mode: u32,
    visits: u32,
}
impl Requeue {
    fn ask(&self, out: &mut Records<'_>, slot: usize, token: u32) {
        let held = Capture(token, self.log.clone());
        let ready = self.ready.clone();
        let mode = self.mode;
        out.wait_for_ready(&self.keys[slot], move || {
            held.poll();
            if mode == 2 && token == 1 && ready.get() {
                panic!("poll");
            }
            ready.get() && token != 2
        });
    }
}
impl Producer for Requeue {
    fn register(&mut self, r: &mut Registrar<'_>) {
        r.name("requeue");
        r.pending_pictures();
        r.look::<Mark>();
        r.pipeline(Pipeline::new(Role::DepthOnly, "unused", &[]));
    }
    fn sync(&mut self, c: &Changes<'_>, out: &mut Records<'_>) {
        if !c.arrival() {
            self.ask(out, 0, 1);
            self.ask(out, 1, 2);
            return;
        }
        self.visits += 1;
        self.log.borrow_mut().push(300 + self.visits);
        if self.visits == 1 {
            self.ask(out, 1, 3);
            self.ask(out, 1, 4);
            self.ask(out, 2, 5);
            if self.mode == 1 {
                out.cancel_wait(&self.keys[1]);
            }
            if self.mode == 3 {
                panic!("producer");
            }
        }
    }
    fn draw(&self, _: Role, _: &mut Pass<'_>) {}
    fn report(&self, _: &ViewMath, _: &mut Reported<'_>) {}
}

fn run(mode: u32) {
    let log = Trace::default();
    let keys = [Rc::new(()), Rc::new(()), Rc::new(())];
    let ready = Rc::new(Cell::new(false));
    let mut renderer = Renderer::new(exact_gpu_device::Capabilities::default(), 1, 1);
    renderer.add(Requeue {
        log: log.clone(),
        keys: keys.clone(),
        ready: ready.clone(),
        mode,
        visits: 0,
    });
    let mut sim = Sim::new::<Stage>((), 1, Identity::default()).unwrap();
    let mut view = View::new(
        ViewId(0),
        Size {
            width: 64.,
            height: 64.,
        },
        1.,
    );
    renderer.advance(&mut sim, &mut [&mut view], 0, &Settings::default());
    ready.set(true);
    for step in 0..3 {
        let result = catch_unwind(AssertUnwindSafe(|| renderer.sync(&sim, &[&view])));
        assert_eq!(result.is_err(), mode >= 2 && step == 0);
        println!(
            "{mode} {step} {:?} {:?} {:?}",
            log.take(),
            keys.each_ref().map(Rc::strong_count),
            renderer.pending_scopes(0)
        );
    }
    drop(renderer);
    assert_eq!(keys.each_ref().map(Rc::strong_count), [1; 3]);
    println!("{mode} close {:?}", log.take());
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for mode in 0..4 {
        run(mode);
    }
}
