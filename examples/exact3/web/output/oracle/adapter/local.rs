pub(super) fn check(script: &str) -> Result<(), String> {
    let msg=crate::output::bytes(|dst|web_output_k::web_local_delivery_check(script.as_bytes(),dst));
    if msg.is_empty(){Ok(())}else{Err(String::from_utf8(msg).unwrap())}
}
