use exact_core::CoreFault;
#[derive(Default)]
struct Held {
    marks: Vec<u64>,
    pages: Vec<u32>,
}
#[derive(Default)]
struct TxnJournal(Vec<u32>);
impl TxnJournal {
    fn before_named(&mut self, slot: u32) -> Result<(), CoreFault> {
        self.0.try_reserve(1)?;
        self.0.push(slot);
        Ok(())
    }
}
include!("private_marks.rs");

pub fn collect() {
    let mut held = Held::default();
    let mut journal = TxnJournal::default();
    let mut data = vec![];
    let mut slots = vec![
        65535u32, 65535, 0, 9, 65, 191, 128, 64, 63, 62, 65535, 129, 191, 500, 500, 129, 64, 65, 1,
        128, 0,
    ];
    let mut seed = 0x65e125u32;
    for _ in 0..96 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        slots.push((seed >> 10) % 256);
    }
    let count = slots.len();
    for at in 0..count * 2 {
        let slot;
        let mode;
        if at < count {
            slot = slots[at];
            let add = held
                .marks
                .get(slot as usize / 64)
                .is_none_or(|m| m & (1 << (slot % 64)) == 0);
            mode = add as u8;
            mark(&mut held, slot, add, &mut journal).unwrap();
        } else {
            slot = journal.0.pop().unwrap();
            mode = 2;
            toggle(&mut held, slot);
        }
        data.extend(slot.to_le_bytes());
        data.push(mode);
        data.extend((held.marks.len() as u32).to_le_bytes());
        data.extend((journal.0.len() as u32).to_le_bytes());
        data.push(held.pages.len() as u8);
        for &page in &held.pages {
            data.extend(page.to_le_bytes());
            data.extend(held.marks[page as usize].to_le_bytes());
        }
    }
    super::save("marks", &data);
}
