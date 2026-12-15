#[cfg(test)]
pub(super) fn manifest_cases()->Vec<(Vec<u8>,String)>{
    let mut results=vec![];
    for triple in ["arm64-apple-ios17.0-simulator","arm64-apple-ios17","arm64-apple-macos14","none","a-apple-watchos"] {
        for count in 1..3 {
            let mut s=vec![];
            super::bridge::field(&mut s,triple);
            let mut dependencies=Vec::new();
            let mut products=Vec::new();
            for (name,path) in [("OneReader","/path/OneReader"),("TwoReader","/path/\"é/TwoReader")].into_iter().take(count){
                super::bridge::field(&mut s,name);
                super::bridge::field(&mut s,path);
                DEPENDENCY_BODY
            }
            let generate=||->Result<String,String>{
                MANIFEST_BODY
                Ok(manifest)
            };
            results.push((s,generate().unwrap_or_else(|e|e)));
        }
    }
    results
}
