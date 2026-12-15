# Keep the public data types. The reference's private context and all
# functions following it are replaced by one call into the K validator.
text=text[:text.index("struct Ctx")].replace('use std::collections::{BTreeMap, BTreeSet};','')
text+="""
pub fn validate(cert: &Certificate) -> Result<Validated,ValidationError> {
    let output=k_call(&serde_json::to_vec(cert).unwrap());
    serde_json::from_str::<(String,usize)>(&output)
        .map(|(obligation,steps_checked)|Validated{obligation,steps_checked})
        .map_err(|_|ValidationError(output))
}
"""
bridge=bridge[:bridge.index('fn forward')].replace('use serde_json::{Value as Json, json};','')
