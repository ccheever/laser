// wire_defaults wire_string_limit wire_check wire_step wire_encode wire_decode wire_variant
use exact_engine_wire::*;
#[test]
fn check_bindings() {
    let b = DecodeBudget::default();
    assert_eq!(b.max_text, 4096);
    assert!(b.check_text(4097).is_err());
    let mut c = CumulativeBudget::sandboxed_widget();
    c.charge_string(1, 1).unwrap();
    assert_eq!(c.strings_used(), 1);
    assert!(c.charge_string(65, 1).is_err());
    assert_eq!(OwnerLife::decode(1), Ok(OwnerLife::HiddenKept));
    assert_eq!(OwnerLife::decode(0), Ok(OwnerLife::Active));
    let msg = Message::GrantCredit(GrantCredit {
        stream_id: 789,
        add_items: 8,
        add_bytes: 4096,
    });
    let bytes = msg.encode().unwrap();
    assert_eq!(bytes.len(), 19);
    assert_eq!(Message::decode(&bytes, &b), Ok(msg));
}
