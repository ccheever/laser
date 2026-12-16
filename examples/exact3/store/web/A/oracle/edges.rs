use super::*;
use codecs::case;

pub fn tests() {
    // First disagreement in the Castagnoli negative control.
    let bytes = random(308);
    let b = &bytes[..1];
    let crc = web::crc32(&[b]);
    let other = format::checksum(&[b]);
    assert_ne!(crc, other);
    case("castseed", 0);
    println!("\tlet data={}",literal(b));
    println!("\treturn sw_crc_eight(prior: 0, bytes: data)=={crc} and sw_checksum(prior: 0, bytes: data)=={other}");
}
