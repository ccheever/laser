fn keys(t: &str) -> (String, String) {
    let mut locale = t.parse::<icu_locale_core::Locale>().unwrap();
    locale.extensions.private.clear();
    locale.extensions.transform.clear();
    locale.extensions.other.clear();
    let full = locale.to_string();
    let nu = icu_locale_core::extensions::unicode::key!("nu");
    let system = locale.extensions.unicode.keywords.get(&nu).cloned();
    locale.extensions.unicode.clear();
    if let Some(value) = system {
        locale.extensions.unicode.keywords.set(nu, value);
    }
    (full, locale.to_string())
}
