use crate::coverage::SpanKeys;
use col_boundary::*;
use exact_collection_api::{CollectionId, Refusal, Ticket, Wire};

#[derive(Default)]
struct Storage {
    live: Vec<u8>,
    index: Vec<u32>,
    bytes: Vec<u8>,
}
#[derive(Default)]
pub(crate) struct Tickets {
    state: Storage,
    #[cfg(debug_assertions)]
    pub(crate) visits: std::cell::Cell<(usize, usize)>,
    #[cfg(test)]
    books: std::collections::BTreeMap<CollectionId, Book>,
}
#[cfg(test)]
#[derive(Default)]
struct Book {
    removed: std::collections::BTreeMap<Vec<u8>, u64>,
    stamps: std::collections::BTreeSet<(u64, Vec<u8>)>,
}
#[derive(Default)]
pub(crate) struct TicketEdits(Storage);

fn grow<T: Default + Clone>(bytes: &mut Vec<T>) {
    bytes.resize((bytes.len() * 2).max(64), T::default())
}

fn wire(ticket: &Ticket) -> Result<Vec<u8>, Refusal> {
    let mut data = vec![];
    ticket.write(&mut data).map_err(|_| Refusal::StaleTicket)?;
    data.truncate(data.len() - 8);
    Ok(data)
}

impl Storage {
    fn add(
        &mut self,
        mode: u32,
        id: u32,
        grant: u64,
        seq: u64,
        wire: &[u8],
        span: Option<&SpanKeys>,
    ) -> Result<(), Refusal> {
        let (prefix, lo, hi) =
            span.map_or((&[][..], &[][..], &[][..]), |s| (&s.prefix, &s.lo, &s.hi));
        loop {
            match col_ticket_add(&mut self.live, mode, id, grant, seq, wire, prefix, lo, hi)
                .unwrap()
            {
                0 => grow(&mut self.live),
                1 => return Ok(()),
                2 => return Err(Refusal::TooManyTickets),
                3 => return Err(Refusal::Exhausted),
                _ => crate::invariant("ticket status"),
            }
        }
    }
}

impl Tickets {
    pub(crate) fn capture(
        &mut self,
        mut ticket: Ticket,
        keys: SpanKeys,
    ) -> Result<Ticket, Refusal> {
        self.state.add(
            0,
            ticket.collection,
            ticket.grant,
            ticket.captured_seq,
            &wire(&ticket)?,
            Some(&keys),
        )?;
        ticket.nonce = u64::from_be_bytes(self.state.live[4..12].try_into().unwrap());
        #[cfg(test)]
        self.books.entry(ticket.collection).or_default();
        Ok(ticket)
    }
    pub(crate) fn cancel(&mut self, grant: u64, ticket: &Ticket) -> Result<(), Refusal> {
        TicketEdits::default().validate(self, grant, ticket)?;
        self.publish(Storage::default(), 1, ticket.nonce);
        Ok(())
    }
    pub(crate) fn end(&mut self, grant: u64) {
        self.publish(Storage::default(), 2, grant);
    }
    pub(crate) fn covers(&self, id: u32, prefix: &[u8], cut: &[u8], forward: bool) -> bool {
        col_ticket_covers(&self.state.live, id, prefix, cut, forward).unwrap()
    }
    pub(crate) fn clear(&mut self) {
        self.publish(Storage::default(), 3, 0);
    }
    fn publish(&mut self, edits: Storage, mode: u32, which: u64) {
        let s = &mut self.state;
        loop {
            let result = col_ticket_publish(
                &mut s.live,
                &mut s.index,
                &mut s.bytes,
                &edits.live,
                &edits.index,
                &edits.bytes,
                mode,
                which,
            )
            .unwrap();
            if result != 0 {
                #[cfg(debug_assertions)]
                self.visit(result as usize - 1, 0);
                break;
            }
            grow(&mut s.bytes);
            grow(&mut s.index);
        }
        #[cfg(test)]
        self.inspect();
    }
    #[cfg(debug_assertions)]
    fn visit(&self, a: usize, b: usize) {
        let (x, y) = self.visits.get();
        self.visits.set((x + a, y + b));
    }

    // Materialize the private test's inspection fields only in the unit test crate.
    #[cfg(test)]
    fn inspect(&mut self) {
        for book in self.books.values_mut() {
            *book = Book::default();
        }
        let s = &self.state;
        let mut i = 12;
        let read = |src: &[u8], at: usize| u32::from_be_bytes(src[at..at + 4].try_into().unwrap());
        while !s.live.is_empty() && i < (read(&s.live, 0) as usize) {
            self.books.entry(read(&s.live, i + 4)).or_default();
            i += read(&s.live, i) as usize;
        }
        for &p in s
            .index
            .iter()
            .skip(2)
            .take(s.index.first().copied().unwrap_or(0) as usize)
        {
            let start = p as usize;
            let id = read(&s.bytes, start);
            let stamp = u64::from_be_bytes(s.bytes[start + 4..start + 12].try_into().unwrap());
            let key =
                s.bytes[start + 16..start + 16 + read(&s.bytes, start + 12) as usize].to_vec();
            let book = self.books.entry(id).or_default();
            book.removed.insert(key.clone(), stamp);
            book.stamps.insert((stamp, key));
        }
    }
}
impl TicketEdits {
    pub(crate) fn validate(
        &self,
        tickets: &Tickets,
        grant: u64,
        ticket: &Ticket,
    ) -> Result<(), Refusal> {
        if col_ticket_valid(
            &tickets.state.live,
            &self.0.live,
            &wire(ticket)?,
            grant,
            ticket.nonce,
        )
        .unwrap()
        {
            Ok(())
        } else {
            Err(Refusal::StaleTicket)
        }
    }
    pub(crate) fn retire(&mut self, id: u32, span: Option<&SpanKeys>) {
        self.0
            .add(if span.is_some() { 1 } else { 2 }, id, 0, 0, &[], span)
            .unwrap()
    }
    pub(crate) fn record(&mut self, tickets: &Tickets, id: u32, key: Vec<u8>, stamp: u64) {
        let s = &tickets.state;
        loop {
            match col_ticket_record(
                &s.live,
                &s.index,
                &s.bytes,
                &mut self.0.index,
                &mut self.0.bytes,
                id,
                &key,
                stamp,
            )
            .unwrap()
            {
                0 => {
                    grow(&mut self.0.index);
                    grow(&mut self.0.bytes);
                }
                1 => break,
                2 => {
                    #[cfg(debug_assertions)]
                    tickets.visit(0, 1);
                    break;
                }
                _ => crate::invariant("record status"),
            }
        }
    }
    pub(crate) fn protected(&self, tickets: &Tickets, id: u32, key: &[u8], capture: u64) -> bool {
        let s = &tickets.state;
        #[cfg(debug_assertions)]
        tickets.visit(0, 1);
        col_ticket_protected(
            &s.index,
            &s.bytes,
            &self.0.index,
            &self.0.bytes,
            id,
            key,
            capture,
        )
        .unwrap()
    }
    pub(crate) fn publish(self, tickets: &mut Tickets) {
        tickets.publish(self.0, 0, 0);
    }
}
#[cfg(test)]
#[path = "../tests/model/ticket_history.rs"]
mod tests;
