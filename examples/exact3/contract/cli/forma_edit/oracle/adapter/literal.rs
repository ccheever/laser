pub(crate) fn string_literal(s:&str)->String{
    String::from_utf8(crate::fe_packet::write(s.len(),|dst|crate::fe::cli_string_literal(s.as_bytes(),dst))).unwrap()
}
