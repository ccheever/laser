use crate::k;

type Words = [u64; 40];
type Label = &'static str;

fn project(words: Words) -> [Work; CAUSES] {
    ::std::array::from_fn(|i| Work {
        bytes: words[i * 4],
        calls: words[i * 4 + 1],
        nanos: words[i * 4 + 2],
        max_nanos: words[i * 4 + 3],
    })
}

struct Recording {
    current: [u32; 2],
    state: [u32; 3],
    work: Words,
    names: Vec<Label>,
    labels: Vec<[u32; 4]>,
    drivers: Vec<Words>,
    rows: Vec<[u64; 5]>,
    pins: Vec<[u64; 4]>,
    loans: Vec<(Label, Vec<u64>)>,
    jobs: Vec<Words>,
    row: fn(&[u8], &[u8]),
}
fn capacity(n: usize, cap: usize) -> usize {
    let size = k::sw_job_storage(n.try_into().unwrap(), cap.try_into().unwrap()).unwrap();
    assert_ne!(size, u32::MAX);
    size as usize
}
impl Recording {
    fn select(&mut self, name: Label) {
        let n = self.names.len();
        let size = capacity(n, self.labels.len());
        if size != self.labels.len() {
            self.labels.resize(size, [0; 4]);
            self.drivers.resize(size, [0; 40]);
            assert!(k::sw_label_grow(self.labels.as_flattened_mut(), n as u32).unwrap());
        }
        let mut link = 0;
        let mut other = &[][..];
        loop {
            link = k::sw_label_probe(
                self.labels.as_flattened(),
                name.as_bytes(),
                other,
                link,
                &mut self.current,
            )
            .unwrap();
            match link {
                u32::MAX => return,
                0 => break,
                _ => other = self.names[link as usize - 1].as_bytes(),
            }
        }
        assert!(k::sw_label_install(
            self.labels.as_flattened_mut(),
            n as u32,
            name.as_bytes(),
            &mut self.current
        )
        .unwrap());
        self.names.push(name);
    }

    fn result(self) -> Reading {
        let label = |link: u64| self.names[link as usize - 1];
        let drivers = self
            .names
            .iter()
            .zip(self.labels)
            .zip(self.drivers)
            .filter_map(|((&name, meta), work)| (meta[3] != 0).then(|| (name, project(work))))
            .collect();
        let jobs = self
            .loans
            .into_iter()
            .zip(self.rows)
            .zip(self.jobs)
            .map(
                |(((reason, inputs), [number, driver, frozen, publisher, bytes]), work)| {
                    let file = number as u32;
                    (
                        file,
                        Job {
                            file,
                            reason,
                            driver: label(driver),
                            inputs,
                            frozen,
                            output: (publisher != 0).then_some(bytes),
                            published_by: (publisher != 0).then(|| label(publisher)),
                            work: project(work),
                        },
                    )
                },
            )
            .collect();
        Reading {
            work: project(self.work),
            jobs,
            drivers,
            driver: label(self.current[0].into()),
            current: self.current[1]
                .checked_sub(1)
                .map(|id| self.pins[id as usize][0] as FileNumber),
            row: self.row,
        }
    }
}
thread_local! {
    static WRITE: RefCell<Option<Recording>> = const { RefCell::new(None) };
}
pub fn start(row: fn(&[u8], &[u8])) {
    let mut r = Recording {
        current: [0; 2],
        state: [0; 3],
        work: [0; 40],
        names: vec![],
        labels: vec![],
        drivers: vec![],
        rows: vec![],
        pins: vec![],
        loans: vec![],
        jobs: vec![],
        row,
    };
    assert!(k::sw_job_reset(&mut r.state, true).unwrap());
    r.select("commit");
    assert!(WRITE.with(|slot| slot.replace(Some(r))).is_none());
}
pub fn finish() -> Reading {
    WRITE
        .with(|slot| slot.take())
        .expect("start the write profile first")
        .result()
}
pub fn driver(driver: Label) {
    WRITE.with_borrow_mut(|slot| {
        if let Some(r) = slot {
            r.select(driver)
        }
    });
}
pub(crate) fn begin(
    file: FileNumber,
    reason: Label,
    inputs: impl Iterator<Item = u64>,
    frozen: u64,
) {
    WRITE.with_borrow_mut(|slot| {
        let Some(r) = slot else {
            return;
        };
        let inputs = inputs.collect();
        let n = r.loans.len();
        let size = capacity(n, r.pins.len());
        if size != r.pins.len() {
            r.pins.resize(size, [0; 4]);
            r.jobs.resize(size, [0; 40]);
            r.rows.resize(size, [0; 5]);
            assert!(k::sw_job_grow(&r.state, r.pins.as_flattened_mut()).unwrap());
        }
        let id = k::sw_profile_begin(
            &mut r.state,
            r.pins.as_flattened_mut(),
            &r.current,
            r.rows.as_flattened_mut(),
            file,
            frozen,
        )
        .unwrap() as usize;
        if id == n {
            r.loans.push((reason, inputs));
        } else {
            r.loans[id] = (reason, inputs);
            r.jobs[id] = [0; 40];
        }
        assert_eq!(id, n);
    });
}
pub(crate) fn published(file: FileNumber, bytes: u64) {
    WRITE.with_borrow_mut(|slot| {
        if let Some(r) = slot {
            k::sw_profile_publish(
                &r.state,
                r.pins.as_flattened(),
                &r.current,
                r.rows.as_flattened_mut(),
                file,
                bytes,
            )
            .unwrap();
        }
    });
}
pub(crate) fn row(key: &[u8], value: &[u8]) {
    if let Some(visit) = WRITE.with_borrow(|slot| slot.as_ref().map(|r| r.row)) {
        visit(key, value);
    }
}
pub(crate) struct Active(u32);
impl Drop for Active {
    fn drop(&mut self) {
        WRITE.with_borrow_mut(|slot| {
            if let Some(r) = slot {
                k::sw_profile_enter(&mut r.current, self.0).unwrap();
            }
        });
    }
}
pub(crate) fn job(file: FileNumber) -> Active {
    Active(WRITE.with_borrow_mut(|slot| {
        let Some(r) = slot else {
            return 0;
        };
        let next = k::sw_profile_job(&r.state, r.pins.as_flattened(), file).unwrap();
        k::sw_profile_enter(&mut r.current, next).unwrap()
    }))
}
pub(crate) struct Span {
    start: Option<Instant>,
    cause: Cause,
    bytes: u64,
}
pub(crate) fn span(cause: Cause, bytes: u64) -> Span {
    Span {
        start: WRITE.with_borrow(|slot| slot.as_ref().map(|_| Instant::now())),
        cause,
        bytes,
    }
}
impl Span {
    pub(crate) fn bytes(mut self, bytes: u64) {
        self.bytes = bytes;
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        let Some(start) = self.start else {
            return;
        };
        let nanos = start.elapsed().as_nanos() as u64;
        WRITE.with_borrow_mut(|slot| {
            let r = slot.as_mut().unwrap();
            assert!(k::sw_profile_charge(
                &r.current,
                r.labels.as_flattened_mut(),
                &mut r.work,
                r.drivers.as_flattened_mut(),
                r.jobs.as_flattened_mut(),
                self.cause as u32,
                self.bytes,
                nanos
            )
            .unwrap());
        });
    }
}
