// The exact Android crate and this host probe use the same Rust build
// settings. K asks for this operation only on the overflowing edge.
// A checked panic occurs before allocation, publication or any edit.
fn assign(state: &mut Vec<u64>, ticket: u64) -> (u64, bool) {
    let mut reply = [0];
    let mut wrapping = false;
    loop {
        match k::ah_http_begin(state, ticket, wrapping, &mut reply).unwrap() {
            -3 => wrapping = std::hint::black_box(u64::MAX) + 1 == 0,
            -1 => state.resize(reply[0] as usize, 0),
            1 => return (reply[0], false),
            2 => return (reply[0], true),
            _ => panic!("invalid transport state"),
        }
    }
}
