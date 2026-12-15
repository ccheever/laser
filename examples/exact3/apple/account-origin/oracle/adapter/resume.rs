pub fn pump(&mut self) -> bool {
    let mut ready = self.starting.as_ref().and_then(|(start, _)| start.take());
    let mut op = k::ao_pump(ready.is_some(), false, self.door.is_some()).unwrap();
    let mut prepared = None;
    let mut installed = None;
    let mut launch = None;
    let mut error = None;
    let mut read = None;
    if op != 1 {
        read = self.unlocking.as_ref().and_then(Start::take);
        op = k::ao_pump(false, read.is_some(), self.door.is_some()).unwrap();
    }
    loop {
        let ok = match op {
            0 => return false,
            1 => {
                let (_, run) = self.starting.take().expect("the start lands once");
                launch = Some(run);
                match ready.take().unwrap() {
                    Ok(value) => prepared = Some(value),
                    Err(why) => error = Some(why),
                }
                error.is_none()
            }
            2 => {
                self.unlocking = None;
                read.as_ref().unwrap().is_ok()
            }
            3 => return self.pump_door(),
            4 => {
                let (envelope, backend, answers) = prepared.take().unwrap();
                let store = Trying::primed(backend, Some(answers));
                match launch.take().unwrap()(envelope) {
                    Ok(value) => installed = Some((store, value)),
                    Err(why) => error = Some(why),
                }
                error.is_none()
            }
            5 => {
                let (store, value) = installed.take().unwrap();
                return self.install(store, value);
            }
            6 => {
                self.refused(error.take().unwrap());
                return false;
            }
            7 => {
                self.shared()
                    .unwrap()
                    .backend()
                    .prime(read.take().unwrap().unwrap());
                true
            }
            8 => {
                let store = self.shared().unwrap();
                store
                    .backend()
                    .trying(|| self.door.as_mut().unwrap().retry_unlock());
                true
            }
            9 => return self.loaded(),
            _ => unreachable!(),
        };
        op = k::ao_resume(op, ok, self.store.is_some(), self.door.is_some()).unwrap();
    }
}
