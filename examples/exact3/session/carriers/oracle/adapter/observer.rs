/// Development observation of successful starts by a session's carrier launcher.
#[derive(Clone, Default)]
pub struct CarrierStarts {
    #[cfg(debug_assertions)]
    count: Option<Arc<Mutex<SesStartCounter>>>,
}

#[cfg(debug_assertions)]
impl CarrierStarts {
    pub fn counting() -> Self {
        let cell = ses_carrier_counter(true, cfg!(target_pointer_width = "32")).unwrap();
        Self {
            count: Some(Arc::new(Mutex::new(cell))),
        }
    }

    pub fn count(&self) -> usize {
        let cell = self
            .count
            .as_ref()
            .expect("observe starts with CarrierStarts::counting");
        ses_carrier_count(*cell.lock().unwrap()).unwrap() as usize
    }
}
