use crate::at_ci as ci;
#[cfg(any(unix,test))]
fn rust_archive_args(target:&str,catalogue:&str,package:&str)->Vec<String>{
    ci::argv(ci::write(|dst| ci::at_catalogue_archive(51,false,target.as_bytes(),catalogue.as_bytes(),package.as_bytes(),dst)))
}
fn rust_archive_in(target:&str,directory:&str,package:&str)->Vec<String>{
    ci::argv(ci::write(|dst| ci::at_catalogue_archive(50,false,target.as_bytes(),directory.as_bytes(),package.as_bytes(),dst)))
}
fn catalogue_flags(flags:&mut Vec<&str>,catalogue:&str,images:bool){
    let bits=ci::at_catalogue_flags(catalogue.as_bytes(),images).unwrap();
    let tokens=["--cfg","exact_vectors","exact_typography","exact_native","exact_scene_admission","exact_canvas_images","exact_vector_images"];
    for i in 0..{
        let token=ci::at_catalogue_cfg(bits,i).unwrap();
        if token==0{break}
        flags.push(tokens[token as usize-1]);
    }
}
fn push_rustflags(args:&mut Vec<String>,flags:&[&str]){
    let (data,ends)=ci::encode(flags);
    let encoded=ci::write(|dst|ci::at_catalogue_rustflags(&data,&ends,dst));
    if let Some((config,value))=encoded.split_once('\0'){args.extend([config.to_owned(),value.to_owned()]);}
}
#[cfg(any(unix,test))]
fn archive_recipes(simulator:bool)->Vec<Vec<String>>{
    (0..).map(|i|ci::argv(ci::write(|dst|ci::at_catalogue_recipe(simulator,i,dst)))).take_while(|v|!v.is_empty()).collect()
}
