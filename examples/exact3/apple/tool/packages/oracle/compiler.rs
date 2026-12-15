fn compile_vectors(){
    use std::path::Path;
    use super::local::Build;
    for dir in [Path::new("/private/out dir"),Path::new(""),Path::new("/tmp/sdk/")] {
    let build=Build{out:dir,cache:dir,resources:dir,sdk:"/SDK",sdk_name:"macosx",triple:"arm64-apple-macos14",clipboard:false};
    for stable in [false,true] {
        for count in 0..3 {
            let flags=crate::strings(&["-Osize","-cache-compile-job"]);
            let search=crate::strings(&["-I","/modules"]);
            let inputs=vec![dir.join("A.swift"),dir.join("B.swift")];
            let mut data=(count as u32).to_le_bytes().to_vec();
            for x in ["LocalOne",build.sdk,build.triple,dir.to_str().unwrap()]{field(&mut data,x);}
            for x in flags[..count].iter().chain(&search){field(&mut data,x);}
            for path in &inputs{field(&mut data,path.to_str().unwrap());}
            let mut result=vec![];
            for x in build.oracle_compile("LocalOne",&inputs,&search,stable,&flags[..count]){field(&mut result,&x);}
            emit("compile",stable.into(),&data,&result);
        }
    }
    }
    for hardened in [false,true] {
        for file in ["/Frameworks/Map.framework","/Frameworks/.framework","Foo.app","A.framework"] {
            let mut dst=vec![];
            for v in super::frameworks::oracle_sign(Path::new(file),"-",hardened).unwrap_or_default() {
                field(&mut dst,&v);
            }
            emit("sign",hardened.into(),file.as_bytes(),&dst);
        }
    }
}
