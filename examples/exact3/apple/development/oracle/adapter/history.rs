struct Tickets(std::cell::RefCell<host::Session>);

impl Default for Tickets {
    fn default() -> Self {
        let mut history = host::Session::new(1).unwrap();
        history.create(0).unwrap();
        Self(std::cell::RefCell::new(history))
    }
}

impl Tickets {
    fn drain(&mut self) -> Vec<Ticket> {
        let mut dst = vec![0; self.0.get_mut().waiting(0).unwrap() as usize];
        assert!(self.0.get_mut().drain(0, &mut dst).unwrap());
        dst
    }
}

// The original private tests read listener.ended directly. Project a
// snapshot only for assertion formatting and comparison, never for lookup.
#[cfg(test)]
impl Tickets {
    fn len(&self) -> usize {
        self.0.borrow_mut().retired(0, &mut []).unwrap() as usize
    }
    fn snapshot(&self) -> Vec<Ticket> {
        let mut dst = vec![0; self.len()];
        let n = self.0.borrow_mut().retired(0, &mut dst).unwrap();
        assert_eq!(n as usize, dst.len());
        dst
    }
}
#[cfg(test)]
impl<const N: usize> PartialEq<[Ticket; N]> for Tickets {
    fn eq(&self, expected: &[Ticket; N]) -> bool {
        self.snapshot().as_slice() == expected
    }
}
#[cfg(test)]
impl std::fmt::Debug for Tickets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.snapshot(), f)
    }
}
