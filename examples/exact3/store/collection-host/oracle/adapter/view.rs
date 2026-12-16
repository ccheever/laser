use crate::source::{capacity, grow};
use crate::{k, schema::SCHEMA, source::error};
use exact_collection::Engine;
use exact_collection_api::{decode_structure, Demand, Wire};
use exact_store_api::Store;

#[derive(Default)]
pub struct ViewPort([u64; 2]);
type Answer = Result<Option<Vec<u8>>, &'static str>;
impl ViewPort {
    pub fn lease(&self) -> u64 {
        k::ch_lease(&self.0).unwrap()
    }
    pub fn take(&mut self, engine: &mut Engine<'_, impl Store>) -> Answer {
        let mut h = vec![0; 8];
        let cmd = k::ch_take(&self.0, &mut h).unwrap();
        self.execute(engine, 0, 15, &[], cmd, h)
    }
    pub fn read(
        &mut self,
        engine: &mut Engine<'_, impl Store>,
        grant: u64,
        op: u8,
        b: &[u8],
    ) -> Answer {
        let mut h = vec![0; capacity(b.len(), 512)];
        let cmd = loop {
            let cmd = k::ch_view(&self.0, op.into(), b, &mut h).unwrap();
            if cmd != 63 {
                break cmd;
            }
            grow(&mut h);
        };
        self.execute(engine, grant, op, b, cmd, h)
    }
    fn execute(
        &mut self,
        engine: &mut Engine<'_, impl Store>,
        grant: u64,
        op: u8,
        b: &[u8],
        cmd: u32,
        mut h: Vec<u64>,
    ) -> Answer {
        let id = h[5];
        let result = match cmd {
            7 => engine
                .open_for(
                    grant,
                    decode_structure::<Demand>(&b[if op == 7 { 0 } else { 8 }..]).unwrap(),
                )
                .map(Some),
            8 => engine.move_to(id, decode_structure::<Demand>(&b[8..]).unwrap()),
            9 => engine.close(id).map(|()| None),
            10 => engine.return_credit(id, h[6]),
            15 => engine.take_receipt(id),
            23 => return Ok(None),
            _ => return Err(error(cmd)),
        };
        let mut body = Vec::new();
        let kind = match result {
            Ok(None) => 0,
            Ok(Some(receipt)) => {
                receipt.write(&mut body).unwrap();
                1
            }
            Err(refusal) => {
                refusal.write(&mut body).unwrap();
                2
            }
        };
        let mut dst = vec![0; capacity(body.len(), 2)];
        h.resize(capacity(body.len(), 512), 0);
        loop {
            let r = k::ch_view_finish(&mut self.0, cmd, id, kind, &body, &mut dst, &mut h).unwrap();
            match r as u32 {
                0 => {
                    dst.truncate((r >> 32) as usize);
                    return Ok(Some(dst));
                }
                13 => grow(&mut h),
                23 => return Ok(None),
                code => return Err(error(code)),
            }
        }
    }
}
