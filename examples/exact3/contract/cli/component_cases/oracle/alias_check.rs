include!("abi/component.rs");
include!("alias_source.rs");

fn write_alias(links: usize, checked: bool) -> String {
    let mut bytes = vec![0; 128];
    loop {
        let n = cli_component_alias_write(links.try_into().unwrap(), checked, &mut bytes).unwrap();
        match n {
            -1 => {
                let size = bytes.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(size > bytes.len(), "alias output exceeds the K slice limit");
                bytes.resize(size, 0);
            }
            -2 => panic!("attempt to subtract with overflow"),
            -3 => panic!("alias count exceeds the K slice limit"),
            _ => {
                bytes.truncate(n.try_into().unwrap());
                return String::from_utf8(bytes).unwrap();
            }
        }
    }
}

fn main() {
    let checked = std::env::args().nth(1).unwrap() == "yes";
    std::panic::set_hook(Box::new(|_| {}));
    let mut counts = [0usize; 2];
    for links in [0, 1, 2, 4, 9, 10, 11, 66, 99, 100, 101, 999, 1000, 1001] {
        let get = |f: fn(usize, bool) -> String| {
            std::panic::catch_unwind(|| f(links, checked)).map_err(|e| {
                e.downcast_ref::<&str>()
                    .copied()
                    .unwrap_or("unknown panic")
                    .to_owned()
            })
        };
        let rust = get(|n, _| alias_chain(n));
        let k = get(write_alias);
        assert_eq!(rust, k, "links={links}");
        assert_eq!(rust.is_err(), checked && links == 0);
        counts[usize::from(rust.is_err())] += 1;
    }
    println!("{counts:?}");
}
