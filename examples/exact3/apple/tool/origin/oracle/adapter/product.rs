use super::origin_k as k;
use std::os::unix::ffi::{OsStrExt,OsStringExt};

fn diagnostic(code:u32,cat:&str,piece:&str)->Failure{
    k::text(|b|k::at_origin_product_error(code,cat.as_bytes(),piece.as_bytes(),b)).into()
}

pub fn build(options:Options)->Result<Product>{
    match k::at_origin_build(false,options.reference,options.development,b"").unwrap(){
        0=>notebook(options,BuildAction::LinkOrigin),
        code=>Err(diagnostic(code,"","")),
    }
}
#[derive(Clone, Copy)]
pub(super) struct Probe<'a>{pub name:&'a str,pub source:&'a Path}

pub fn build_probe(name:&str,source:&Path)->Result<Product>{
    match k::at_origin_build(true,false,false,name.as_bytes()).unwrap(){
        1=>notebook(Options{simulator:true,reference:false,development:false},BuildAction::LinkOriginProbe(Probe{name,source})),
        code=>Err(diagnostic(code,"","")),
    }
}
fn notebook(options:Options,action:BuildAction<'_>)->Result<Product>{
    app_product_at(options,(&k::asset(10),&root().join(k::asset(9))),true,false,None,action,None)
}

fn directory(out:&Path,private:Option<&Path>,probe:bool, (col,timer):(OriginCollection,bool),suffix:&str)->PathBuf{
    let home=product_directory("simulator-notebook-origin-probes");
    let data=k::bytes(|b|k::at_origin_directory(col as u32,timer,probe,private.is_some(),out.as_os_str().as_bytes(),
        private.unwrap_or(Path::new("")).as_os_str().as_bytes(),home.as_os_str().as_bytes(),suffix.as_bytes(),b));
    PathBuf::from(std::ffi::OsString::from_vec(data))
}

#[cfg(test)]
fn archive_directory(out:&Path,private:Option<&Path>,probe:bool,selection:(OriginCollection,bool))->PathBuf{
    directory(out,private,probe,selection,"")
}

fn recipe(out:&Path,target:&str,probe:bool,col:OriginCollection,timer:bool,suffix:&str,flags:&[&str],debug:bool,literal:bool,appkit:bool)
    ->Result<(std::process::Command,Vec<String>)>{
    let private=std::env::var_os("EXACT_HOURLY_PRIVATE_TARGET").map(PathBuf::from);
    let dir=directory(out,private.as_deref(),probe,(col,timer),suffix);
    let input=flags.join("\0");
    let emit=|b:&mut[u8]|k::at_origin_command(col as u32,probe,timer,debug,literal,appkit,target.as_bytes(),dir.as_os_str().as_bytes(),input.as_bytes(),b);
    if emit(&mut []).unwrap()==-9223372036854775807{return Err(diagnostic(5,"",""))}
    let mut args=k::words(k::text(emit));
    Ok((catalogue::device_cargo(&root(),&dir,&mut args)?,args))
}

pub fn build_target_origin_archive(out:&Path,target:&str,deploy:Option<&str>,envelope:&[u8],timer:bool,catalogue:&str,images:bool,literal:bool)
    ->Result<(PathBuf,String,String)>{
    build_target_origin_archive_with_options(out,target,deploy,envelope,timer,catalogue,images,literal,false,false)
}
pub fn build_target_origin_archive_with_options(out:&Path,target:&str,deploy:Option<&str>,envelope:&[u8],timer:bool,catalogue:&str,images:bool,literal:bool,debug:bool,appkit:bool)
    ->Result<(PathBuf,String,String)>{
    let mut state=0;
    let mut kind=None;
    let mut flags=vec![];
    let mut suffix=String::new();
    let mut cmd=None;
    let mut messages=String::new();
    let mut archive=None;
    let (mut h,mut s)=(String::new(),String::new());
    loop {
        state=k::at_build_target_origin_archive(state,deploy.is_some(),false,archive.is_some()).unwrap();
        match state {
            1=>kind=Some(OriginCollection::for_envelope(envelope)?),
            2=>{
                catalogue_flags(&mut flags,catalogue,images);
                suffix=k::text(|b|k::at_origin_suffix(catalogue.as_bytes(),!flags.is_empty(),images,literal,appkit,debug,b));
            }
            3=>cmd=Some(recipe(out,target,false,kind.unwrap(),timer,&suffix,&flags,debug,literal,appkit)?),
            4=>{cmd.as_mut().unwrap().0.env("MACOSX_DEPLOYMENT_TARGET",deploy.unwrap());},
            5=>{
                let (cargo,argv)=cmd.take().unwrap();
                messages=catalogue::run_recipe_command(&root(),cargo,"cargo",&argv)?;
            }
            6=>archive=core_product::artifact_archive(&messages,&k::asset(7)),
            7=>((h,s),_)=crate::selection::swift_origin_registry(envelope)?,
            8=>s=k::text(|b|k::at_origin_appkit(s.as_bytes(),b)),
            10=>return Err(diagnostic(6,"","")),
            0=>return Ok((archive.unwrap(),h,s)),
            _=>unreachable!(),
        }
    }
}
pub(super) fn product_archive(out:&Path,target:&str,cat:&str,piece:&str,(probe,origin,timer):(bool,&origin::Origin,bool))->Result<PathBuf>{
    match k::at_origin_product_archive(origin.account.is_some(),cat.as_bytes(),piece.as_bytes()).unwrap(){
        1=>super::account_origin::archive(target),
        0=>archive(out,target,cat,piece,(probe,origin.collection,timer)),
        _=>Err(diagnostic(4,cat,piece)),
    }
}
pub(super) fn archive(out:&Path,target:&str,cat:&str,piece:&str,selection:(bool,OriginCollection,bool))->Result<PathBuf>{
    let (cargo,args)=command(out,target,(cat,piece),selection)?;
    let messages=catalogue::run_recipe_command(&root(),cargo,"cargo",&args)?;
    core_product::artifact_archive(&messages,&k::asset(7)).ok_or_else(||diagnostic(6,"",""))
}
pub(super) fn command(out:&Path,target:&str,(cat,piece):(&str,&str),(probe,col,timer):(bool,OriginCollection,bool))->Result<(std::process::Command,Vec<String>)>{
    if k::at_origin_product_archive(false,cat.as_bytes(),piece.as_bytes()).unwrap()!=0{return Err(diagnostic(4,cat,piece))}
    recipe(out,target,probe,col,timer,"",&[],false,false,false)
}
pub(super) fn link(args:&mut Vec<String>,(bundle,id,sim):(&Path,&str,bool),origin:&origin::Origin)->Result<()>{
    let mut stage=0;
    let account=origin.account.is_some();
    loop {
        stage=k::at_origin_link(stage,account,sim,false).unwrap();
        match stage {
            1=>super::account_origin::entitle(args,bundle,id)?,
            3|4=>args.extend(k::words(k::text(|b|k::at_origin_start_arg(stage==4,b)))),
            2=>fs::write(bundle.join(k::asset(2)),&origin.envelope).map_err(|e|e.to_string())?,
            0=>return Ok(()),
            _=>unreachable!(),
        }
    }
}
pub(super) fn identifiers(h:&mut String,s:&mut String){*h+=&k::asset(5);*s+=&k::asset(6);}
pub(super) fn startup(h:&mut String,s:&mut String,sources:&mut Vec<PathBuf>,sim:bool,clock:bool,probe:Option<Probe<'_>>,account:Option<&str>){
    let path=probe.map_or(&[][..],|p|p.source.as_os_str().as_bytes());
    let part=|i|k::bytes(|b|k::at_origin_startup(i,account.is_some(),sim,clock,probe.is_some(),s.as_bytes(),account.unwrap_or("").as_bytes(),path,b));
    *h+=&String::from_utf8(part(0)).unwrap();
    let replacement=String::from_utf8(part(1)).unwrap();
    for i in [2,3]{
        let file=part(i);
        if !file.is_empty(){
            if probe.is_some() && account.is_none() && i==2+sim as u32 {sources.push(probe.unwrap().source.to_owned());}
            else {sources.push(root().join(std::ffi::OsString::from_vec(file)));}
        }
    }
    *s=replacement;
}
