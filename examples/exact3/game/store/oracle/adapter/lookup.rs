// Call the stock function and the emitted adapter with the same compiler flags.
#[allow(dead_code, unused_imports)]
mod k {
    include!(env!("STORE_BINDINGS"));
}
type Lookup = fn(&[(ListId, u32)], ListId, u32, &str) -> usize;

fn outcome(f: Lookup, bases: &[(ListId, u32)], list: u64, index: u32) -> Result<usize, String> {
    std::panic::catch_unwind(|| f(bases, ListId(list), index, "Key")).map_err(|message| {
        if let Some(text) = message.downcast_ref::<&str>() {
            return text.to_string();
        }
        *message.downcast::<String>().unwrap()
    })
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut bases: Vec<_> = (0..65).map(|n| (ListId(n), n as u32)).collect();
    bases.push((ListId(64), 0));
    bases.push((ListId(65), u32::MAX));
    let mut checked = 0;
    for list in [0, 31, 32, 63, 64, 65, 66] {
        for index in [0, 1, u32::MAX - 64, u32::MAX - 63, u32::MAX] {
            let expected = outcome(stock::listed_slot, &bases, list, index);
            let actual = outcome(adapted::listed_slot, &bases, list, index);
            assert_eq!(actual, expected, "list {list}, index {index}");
            if list == 64 && index == u32::MAX {
                if cfg!(store_wrapping) {
                    assert_eq!(actual, Ok(63));
                } else {
                    assert_eq!(actual.unwrap_err(), "attempt to add with overflow");
                }
            }
            checked += 1;
        }
    }
    println!("{checked}");
}
