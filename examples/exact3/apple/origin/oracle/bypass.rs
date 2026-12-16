// Negative controls on the generated boundary. Every witness has a
// non-default answer so an early successful return cannot pass unnoticed.
#[path = "faulted.rs"]
mod k;
fn main() {
    macro_rules! expect {
        ($name:ident($($arg:expr),*), $answer:expr) => {
            if k::$name($($arg),*).unwrap() != $answer {
                println!("detected {}", stringify!($name));
                std::process::exit(23)
            }
        };
    }
    expect!(ao_product(true, false), 0x10801);
    expect!(ao_account(true), 3);
    expect!(ao_register(&mut [0; 7], 6), 2);
    expect!(ao_scan(0, b"\x04", &[], b""), 1);
    expect!(ao_check_links(&[0; 7], 1, 0, 0, false, 0, 0), 1);
    expect!(ao_start(true, 0, 0, false), true);
    expect!(ao_draw(0), true);
    expect!(ao_bind(255, true), 31);
    expect!(ao_style(1, true), 2);
    expect!(ao_partition(b"ab", b"c", false), 18093283177085854249);
    expect!(ao_collection(true, 0, true), 2);
    expect!(ao_entry(true, true), 7);
    expect!(ao_read(b"hello"), 5);
    expect!(ao_scheme(b"a:b"), true);
    expect!(ao_base(3., 2.), 1.);
    expect!(ao_elapsed(4., 2.), 2.);
    expect!(ao_deadline(5., 2.), 7.);
    expect!(ao_leeway(100., 20., 1.), 8.);
    expect!(ao_due(3., 3.), true);
    expect!(ao_route(1, true, false), 1);
    expect!(ao_drain(&mut [0; 2], false, true), 3);
    expect!(ao_arrive(false, true, true, true), 4);
    expect!(ao_verdict(0, 0), true);
    expect!(ao_session(1, 1, true), 2);
    expect!(ao_native(39), true);
    expect!(ao_dialog(2), 2);
    expect!(ao_image(b"x", 1, 0, 1), true);
    expect!(ao_images(1, true, true, 1), 1);
    expect!(ao_accept(1, 0), true);
    expect!(ao_view(4, true, true), 4);
    expect!(ao_begin(&mut [0; 3], true), 1);
    expect!(ao_window(b"abc\xf0", 5), 3);
    expect!(ao_path(b"x", &mut []), 1);
    expect!(ao_attempt(&mut [3], 1), 1);
    expect!(ao_retry(true, true), 2);
    expect!(ao_message(b"a", &mut []), 2);
    expect!(ao_remaining(true, 1, 1), 1000000001);
    expect!(ao_access(0, 0), 1);
    expect!(ao_signal(false, false, 0), 2);
    expect!(ao_directory(0, false, true), 2);
    expect!(ao_directory_result(1, 0), 1);
    expect!(ao_diagnostic(6, 0, b"io", b"", &mut []), 33);
    expect!(ao_boot(1., 0.), 1f64.to_bits());
    expect!(ao_bracket(&mut [0; 4], 0., 2.), true);
    expect!(ao_wall(2., 100.), 1900.);
    expect!(ao_zone(-3600), -60.);
    expect!(ao_local(0), true);
    expect!(ao_live(1., 2.), 3.);
    expect!(ao_open(2, false, false), 7);
    expect!(ao_time(false, true, 0, false, false), 1);
    expect!(ao_offset(true, 4.), 4.);
    expect!(ao_lend(false, true), 1);
}
