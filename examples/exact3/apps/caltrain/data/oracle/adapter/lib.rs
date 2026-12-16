mod limits;
use limits::width;
mod k {
    include!(env!("APP_BINDINGS"));
}
use exact_data_seam::exact_canvas::{Context2d, DrawError, Frame};
use exact_data_seam::{DataError, DataSource, Value};
include!("constants.rs");
include!("wire.rs");
pub fn distance_m(a: (f64, f64), b: (f64, f64)) -> f64 {
    k::ct_distance(a.0, a.1, b.0, b.1).unwrap()
}
fn inputs(args: &[Value]) -> Vec<u8> {
    let mut a = vec![];
    for v in args {
        encode(v, &mut a)
    }
    a
}
pub mod map {
    use super::*;
    pub fn train_progress(board: &Value, now: f64) -> Option<f64> {
        let t = k::ct_progress_of(&inputs(std::slice::from_ref(board)), now).unwrap();
        (t >= 0.).then_some(t)
    }
    pub fn draw(args: &[Value], ctx: &Context2d, frame: &Frame) -> Result<bool, DrawError> {
        invoke("map", args, ctx, frame)
    }
    pub(super) fn invoke(
        surface: &str,
        args: &[Value],
        ctx: &Context2d,
        frame: &Frame,
    ) -> Result<bool, DrawError> {
        let mut b = vec![0; width(surface.len() + 512) as usize];
        let n = k::ct_draw(
            surface.as_bytes(),
            &inputs(args),
            frame.width,
            frame.height,
            &mut b,
        )
        .unwrap();
        let v = read(&mut &b[..n as usize]);
        let Value::List(commands) = v else {
            return Err(v.as_str().unwrap().to_string().into());
        };
        for command in commands.iter() {
            let Value::Record(r) = command else {
                unreachable!()
            };
            let color = r[0].as_str().unwrap();
            let [x, y, w, h] = [1, 2, 3, 4].map(|i| r[i].as_number().unwrap());
            if color.is_empty() {
                ctx.clear_rect(x, y, w, h)
            } else {
                ctx.set_fill_style_str(color);
                ctx.fill_rect(x, y, w, h)
            }
        }
        Ok(false)
    }
    #[cfg(test)]
    include!(concat!(env!("TEST_DIR"), "/map.inc"));
}
#[derive(Debug, Default)]
pub struct Caltrain;
fn metadata() -> Value {
    let mut b = [0; 128];
    let n = k::ct_metadata(&mut b).unwrap();
    read(&mut &b[..n as usize])
}
impl DataSource for Caltrain {
    fn app_id(&self) -> &str {
        // Rust answers a constant borrowed for `&self`. K is asked on every
        // call; its first answer is kept so the borrow can outlive the call,
        // and a later answer that differs is refused.
        static NAME: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        let Value::Record(r) = metadata() else {
            unreachable!()
        };
        let name = r[0].as_str().unwrap();
        let kept = NAME.get_or_init(|| name.to_string());
        assert_eq!(kept, name);
        kept
    }
    fn canvas_surfaces(&self) -> Vec<(String, usize)> {
        let Value::Record(r) = metadata() else {
            unreachable!()
        };
        vec![(
            r[1].as_str().unwrap().into(),
            r[2].as_number().unwrap() as usize,
        )]
    }
    fn draw_2d(
        &mut self,
        surface: &str,
        args: &[Value],
        ctx: &Context2d,
        frame: &Frame,
    ) -> Result<bool, DrawError> {
        map::invoke(surface, args, ctx, frame)
    }
    fn query(&mut self, src: &str, args: &[Value]) -> Result<Value, DataError> {
        let a = inputs(args);
        let mut b = vec![0; width(8192 + src.len() + a.len()) as usize];
        let n = k::ct_query(src.as_bytes(), &a, &mut b).unwrap() as usize;
        let mut view = &b[..n];
        if view[0] < 8 {
            return Ok(read(&mut view));
        }
        let msg = read(&mut &view[1..]).as_str().unwrap().to_string();
        Err(match view[0] {
            8 => DataError::BadArguments(msg),
            9 => DataError::Unavailable(msg),
            10 => DataError::UnknownSource(msg),
            _ => unreachable!(),
        })
    }
}
#[cfg(test)]
include!(concat!(env!("TEST_DIR"), "/lib.inc"));
#[cfg(test)]
mod widget {
    use super::*;
    include!(concat!(env!("TEST_DIR"), "/widget.inc"));
}
