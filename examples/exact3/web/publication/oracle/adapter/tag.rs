mod k {
    include!(env!("BINDINGS"));
}

pub fn valid_custom_element_tag(tag: &str) -> bool {
    k::web_valid_custom_element_tag(tag.as_bytes()).unwrap()
}
