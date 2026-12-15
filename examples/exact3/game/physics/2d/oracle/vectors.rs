use exact_game_math::Vec2 as V;
use exact_game_physics_2d::{Shapes2D, StepError};

fn validate(chain: bool, points: &[[f32; 2]]) {
    let v = vec![points.iter().map(|&[x, y]| V::new(x, y)).collect()];
    let result = if chain { Shapes2D::seal(vec![], v) } else { Shapes2D::seal(v, vec![]) };
    let code = match result {
        Ok(_) => 0,
        Err(StepError::Invalid("nonfinite scalar")) => 1,
        Err(StepError::Invalid("shape vertices")) => 2,
        Err(StepError::Invalid("convex winding")) => 3,
        other => panic!("{other:?}"),
    };
    let words: Vec<_> = points.iter().flatten().map(|n| n.to_bits()).collect();
    println!(r#"["validate",[{words:?},{chain}],[{code}]]"#);
}
fn main() {
    include!(concat!(env!("S"),"/fixtures.rs"));
    let mut state = 0xa4311_u32;
    for chain in [false, true] {
        let triangle = [[0.,0.],[1.,0.],[0.,1.],[-1.,0.]];
        for len in 0..=4 { validate(chain, &triangle[..len]); }
        for i in 0..4 {
            for value in [f32::INFINITY, f32::NAN, f32::NEG_INFINITY] {
                let mut v=triangle;
                v[i][i%2]=value;
                validate(chain,&v);
            }
            let mut v=triangle;
            v[i]=v[(i+1)%4];
            validate(chain,&v);
        }
        for v in [
            [[0.,0.],[0.,1.],[1.,0.]],
            [[0.,0.],[1.,0.],[2.,0.]],
            [[0.,0.],[1e20,0.],[0.,1e20]],
            [[-2e38,0.],[-1e38,0.],[2e38,1.]],
            [[0.,0.],[f32::from_bits(1),0.],[0.,1.]],
        ] { validate(chain,&v); }
        for _ in 0..10 {
            let points: [[f32;2];5]=std::array::from_fn(|_| std::array::from_fn(|_| {
                state=state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 28) as f32 - 8.
            }));
            validate(chain,&points);
        }
    }
}
