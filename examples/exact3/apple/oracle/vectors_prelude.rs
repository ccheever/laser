#![allow(dead_code,unused_imports,unused_variables,unused_mut)]
macro_rules! case {
    ($name:ident, $value:expr, $($arg:expr),+ $(,)?) => {{
        let values=[$(format!("{:?}",$arg)),+];
        println!("[\"{}\",[{}],{:?}]",stringify!($name),values.join(","),$value);
    }};
}
