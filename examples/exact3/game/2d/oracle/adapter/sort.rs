use crate::{g2 as k, Blend, Order};
use std::ops::Range;
include!("bands.rs");

fn checked(key: u64, y: f32) -> u64 {
    if key == u64::MAX {
        crate::refusal::order_y(y);
    }
    key
}

pub(crate) fn pack(blend: Blend, layer: i16, order: Order, y: f32) -> u64 {
    let (mode, bits) = match order {
        Order::Y => (0, y.to_bits()),
        Order::Key(v) => (1, v as u32),
    };
    checked(
        k::g2_pack(blend as u32, layer as u16 as u32, mode, bits).unwrap(),
        y,
    )
}

pub(crate) fn rekey_y(key: u64, y: f32) -> u64 {
    checked(k::g2_rekey_y(key, y.to_bits()).unwrap(), y)
}

pub(crate) fn decode_order(key: u64) -> Order {
    match k::g2_decode_order(key).unwrap() {
        0 => Order::Y,
        raw => Order::Key(raw as i32),
    }
}
