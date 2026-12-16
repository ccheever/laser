#[derive(Default)]
struct BookLoan<'a> {
    arguments: Option<&'a [Value]>,
    value: Option<&'a Value>,
    seal: Option<&'a str>,
}

impl<const DATA: bool, const SELECT: u32> Session<DATA, SELECT> {
    fn book_step(&self, mode: u32, reply: u32, cursor: &mut [u64]) -> u32 {
        port::native::ffi::cp_session_book_step(
            mode, DATA, self.state.as_ref().is_some(), self.state.as_ref().is_some_and(|s| s.data.is_some()),
            reply, cursor,
        ).unwrap()
    }

    fn book_view(&self, mode: u32, name: &str) -> Option<BookLoan<'_>> {
        use exact_core_eval::ResourcePart::{Pending, Failed};
        let state = self.state.as_ref();
        let data = state.and_then(|s| s.data.as_ref());
        let mut loan = BookLoan::default();
        let mut cursor = [0; 2];
        let mut reply = 0;
        let mut index = 0;
        loop {
            let code = self.book_step(mode, reply, &mut cursor);
            reply = 2;
            match code {
                0 => return None,
                1 => {
                    let rows = self.plan.resources.iter().map(|r| (self.plan.str(r.name), false));
                    if let Some(i) = self.port.named(name, rows) { index = i as usize; }
                    else { reply = 1; }
                }
                2 | 3 => {
                    let part = if code == 2 { Failed } else { Pending };
                    let at = data.unwrap().cell(index, part);
                    match state.unwrap().graph.slots.get(at) {
                        None => reply = 1,
                        Some(cell) if cell.value == Value::Bool(true) => reply = 3,
                        Some(_) => (),
                    }
                }
                4 => {
                    loan.arguments = data.unwrap().resource_asked(index);
                    if loan.arguments.is_none() { reply = 1; }
                }
                5 => {
                    loan.value = self.resource_value(index);
                    if loan.value.is_none() { reply = 1; }
                }
                6 => {
                    if !self.port.resource_visible(cursor[1] == 1, cursor[1] == 2, loan.value,
                        || data.unwrap().stand_in(index)) { reply = 1; }
                }
                7 => {
                    loan.seal = data.unwrap().account_seal();
                    if loan.seal.is_none() { reply = 1; }
                }
                9 => return Some(loan),
                _ => panic!("book request {code}"),
            }
        }
    }
}
