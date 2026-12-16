pub(super) fn harvest_names(rows: &mut Vec<serde_json::Value>) {
    for c in ['0','9','a','f','A','F','G','g','/',':','@','`'] {
        for count in [63,64,65] {
            let name=c.to_string().repeat(count);
            rows.push(serde_json::json!(["digest",name,is_digest(&name)]));
        }
    }
    for text in ["", "abc", "{","{}","a\0b","0123456789abcdefghijklmnopqrstuvwxyz0123456789abcdefghij"] {
        rows.push(serde_json::json!(["hash",text,format!("{:x}",Sha256::digest(text.as_bytes()))]));
    }
}
