fn b(s: &[u8]) -> String {
    let bytes: String = s.iter().map(|c| format!("\\x{c:02x}")).collect();
    format!("b\"{bytes}\"")
}
fn case(name: &str, expr: String) {
    println!("@export_abi\npub fn test_{name}() -> bool:\n  facets no_gc, fuel\n  return {expr}\n");
}
use exact_subtle_crypto::*;
fn main(){
    for (i,(opening,k,v,n)) in [(false,32,8,1),(false,24,12,1),(true,0,0,0),(false,16,12,0)].into_iter().enumerate(){
        let op=if opening {aes_gcm_decrypt} else {aes_gcm_encrypt};
        let code=match op(&vec![0;k],&vec![0;v],b"",&vec![0;n]){
            Ok(_)=>0,Err(CryptoError::InvalidKeyLength{..})=>2, Err(CryptoError::InvalidIvLength{..})=>3,
            Err(CryptoError::OperationFailed{..}) if n<16=>1,x=>panic!("{x:?}")
        };
        case(&format!("sc_check{i}"),format!("sc_check(opening: {opening}, k: {k}, iv: {v}, n: {n})=={code}"));
    }
}
