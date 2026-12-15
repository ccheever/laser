use crate::{
    k,
    schema::SCHEMA,
    source::{error, frame},
};
use exact_collection::Engine;
use exact_collection_api::{decode_structure, Demand, Receipt, Refusal};
use exact_store_api::Store;

#[derive(Default)]
pub struct ViewPort([u64; 2]);
type Answer = Result<Option<Vec<u8>>, &'static str>;
impl ViewPort {
    pub fn lease(&self) -> u64 {
        self.0[1]
    }
    pub fn take(&mut self, engine: &mut Engine<'_, impl Store>) -> Answer {
        self.read(engine, 0, 15, &[])
    }
    pub fn read(
        &mut self,
        engine: &mut Engine<'_, impl Store>,
        grant: u64,
        op: u8,
        b: &[u8],
    ) -> Answer {
        let mut h = vec![0; 512 + b.len()];
        let cmd = loop {
            let cmd = k::ch_view(&self.0, op.into(), b, &mut h).unwrap();
            if cmd != 63 {
                break cmd;
            }
            h.resize(h.len() * 2, 0);
        };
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
        let (tag, lease) = match &result {
            Ok(Some(Receipt { lease, .. })) => (1, *lease),
            Ok(None) => (0, 0),
            Err(Refusal::OversizeDemand(_)) => (2, 0),
            Err(_) => (3, 0),
        };
        match k::ch_packet(&mut self.0, cmd, tag, id, lease).unwrap() {
            23 => Ok(None),
            7 => frame(&SCHEMA, &result.unwrap_err())
                .map(Some)
                .map_err(|_| "encode the view size refusal"),
            8 => frame(&SCHEMA, &result.unwrap().unwrap())
                .map(Some)
                .map_err(|_| "encode the view receipt"),
            48 => Err(result.unwrap_err().remedy()),
            _ => unreachable!(),
        }
    }
}
