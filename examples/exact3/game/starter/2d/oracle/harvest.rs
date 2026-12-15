use super::*;
#[test]
fn harvest(){
    let v=format!("pub fn test_st_default() -> bool:\n\treturn st_default()=={}\n",Args::default().stride);
    std::fs::write(std::env::var("VECTORS").unwrap(),v).unwrap();
}
