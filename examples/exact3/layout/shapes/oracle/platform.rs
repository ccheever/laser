// The alternate package differs only in the calls to hypot and sqrt.
// These public Rust types are distinct, but use the same layout-unit crate.
use super::{PlacedShape, ShapeOutside as S, WrapFlow as W};
use platform_shapes::{PlacedShape as P, ShapeOutside as T, WrapFlow as F};

pub fn convert(s: &PlacedShape) -> P {
    let shape = match s.shape.clone() {
        S::Inset { rect, radii } => T::Inset { rect, radii },
        S::Circle { cx, cy, r } => T::Circle { cx, cy, r },
        S::Ellipse { cx, cy, rx, ry } => T::Ellipse { cx, cy, rx, ry },
        S::Polygon { points, even_odd } => T::Polygon { points, even_odd },
        S::AlphaMask {
            width,
            height,
            threshold,
            data,
        } => T::AlphaMask {
            width,
            height,
            threshold,
            data,
        },
    };
    P {
        shape,
        origin: s.origin,
        shape_margin: s.shape_margin,
        wrap_flow: match s.wrap_flow {
            W::Both => F::Both,
            W::Start => F::Start,
            W::End => F::End,
            W::Clear => F::Clear,
        },
    }
}
