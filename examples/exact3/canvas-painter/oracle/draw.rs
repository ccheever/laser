// A single callback must exhaust the point budget before publication.
use exact_canvas::list::{Op, Writer};
use exact_canvas_painter as stock;
use k_painter as port;

fn main() {
    let mut w = Writer::new();
    w.op(Op::Image, &[7., 115.]);
    let draws = 1_100_000;
    for _ in 0..draws {
        w.op(
            Op::DrawImage,
            &[7., 0., 0., 1., 1., 2., 3., f64::from_bits(1), 4.],
        );
    }
    let bytes = w.finish();
    macro_rules! attempt {
        ($p:ident) => {{
            let mut c = $p::Context::new([8, 8]).unwrap();
            c.add_image(
                "s",
                $p::Image {
                    width: 1,
                    height: 1,
                    pixels: vec![[9, 8, 7, 255]],
                },
            )
            .unwrap();
            match c.translate(&[&bytes]) {
                Err(err) => format!("{err:?} {err}"),
                Ok(list) => format!("Ok({})", list.0.len()),
            }
        }};
    }
    let expected = attempt!(stock);
    assert!(
        expected.starts_with("Exhausted(\"a flattened image\")"),
        "{expected}"
    );
    let actual = attempt!(port);
    assert_eq!(actual, expected);
    println!("{draws} {actual}");
}
