use super::*;
use exact_data_seam::exact_canvas::{Causes, Context2d, Env, Frame, Rgba};
use exact_data_seam::{DrawReply, DrawRequest};

pub struct Recorders(state::host::Session, Vec<Context2d>);
impl Default for Recorders {
    fn default() -> Self {
        Self(owner(), vec![])
    }
}
pub fn draw_request(r: &DrawRequest<'_>) -> Result<Vec<u8>, String> {
    encode(1, Fields::draw(r))
}
pub fn read_draw_reply(data: &[u8]) -> Result<DrawReply, String> {
    let mut v = decode(6, data, Fields::default(), None)?;
    Ok(DrawReply {
        lists: (0..v.word()).map(|_| v.bytes().into()).collect(),
        wants_frame: v.flag(),
        error: v.optional(),
        notes: vec![],
    })
}
impl<D: DataSource> Session<D> {
    pub fn draw(&mut self, slots: &mut Recorders, input: &[u8]) -> Result<(), String> {
        let mut v = decode(1, input, Fields::default(), None)?;
        let canvas = v.word();
        let retire = v.flag();
        let generation = if retire { 0 } else { v.word() as u32 };
        let action = slots
            .0
            .select(0, canvas, generation, retire)
            .map_err(error)?;
        let i = (action >> 2) as usize;
        match action {
            u32::MAX => return self.publish(10, Fields::default()),
            4294967294 => return Err("logic ABI recorder allocation failed".into()),
            _ => match action & 3 {
                1 => slots.1.push(Context2d::new()),
                2 => slots.1[i] = Context2d::new(),
                3 => {
                    slots.1.swap_remove(i);
                    return self.publish(10, Fields::default());
                }
                _ => (),
            },
        }
        let seq = v.word();
        let surface = v.text();
        let Value::List(args) = v.args() else {
            unreachable!()
        };
        let names = v.strings();
        let frame = Frame {
            time: f64::from_bits(v.word()),
            mounted: f64::from_bits(v.word()),
            cause: Causes(v.word() as u8),
            width: f64::from_bits(v.word()),
            height: f64::from_bits(v.word()),
            pixel_width: v.word() as u32,
            pixel_height: v.word() as u32,
            scale: f64::from_bits(v.word()),
        };
        let current_color = v.flag().then(|| Rgba {
            r: v.word() as u8,
            g: v.word() as u8,
            b: v.word() as u8,
            a: f64::from_bits(v.word()),
        });
        let (rtl, p3) = (v.flag(), v.flag());
        let ctx = slots.1[i].clone();
        ctx.set_env(Env {
            canvas,
            text: None,
            images: Default::default(),
            current_color,
            rtl,
            p3,
        });
        let req = DrawRequest {
            canvas,
            generation,
            seq,
            surface,
            args: &args,
            names: &names,
            frame,
            current_color,
            rtl,
            p3,
        };
        let reply = self.data.draw(&req, &ctx);
        self.publish(6, Fields::lists(reply))
    }
    #[doc(hidden)]
    pub fn exported_draw(&mut self, input: &[u8]) -> Result<(), String> {
        // The exported module keeps its per-thread recorder bank until
        // thread exit. K indexes both the session bank and each canvas.
        thread_local! {
            static BANK: RefCell<(state::host::Session,Vec<Recorders>)> =
                RefCell::new((owner(),Vec::new()));
        }
        BANK.with(|bank| {
            let mut bank = bank.borrow_mut();
            let action = bank
                .0
                .select(0, self as *mut Self as usize as u64, 0, false)
                .map_err(error)?;
            match action & 3 {
                0 => (),
                1 => bank.1.push(Recorders::default()),
                _ => return Err("logic ABI recorder allocation failed".into()),
            }
            self.draw(&mut bank.1[(action >> 2) as usize], input)
        })
    }
}
