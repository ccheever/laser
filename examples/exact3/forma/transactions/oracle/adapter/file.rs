use crate::{k,View};
impl FileEdit{
    /// Lines added and removed.
    pub fn changed_lines(&self)->Vec<String>{
        let b=crate::loan(|dst|k::forma_changed_lines(self.diff.as_bytes(),dst).unwrap());
        let mut v=View(&b);let mut out=vec![];
        while !v.0.is_empty(){out.push(v.text())}
        out
    }
}
fn failure(reason:u32,path:&Path,temp:&Path,err:&str)->String{
    crate::text(|dst|k::forma_file_error(reason,path.to_string_lossy().as_bytes(),temp.to_string_lossy().as_bytes(),err.as_bytes(),dst).unwrap())
}
/// Execute file and edit requests until K publishes or refuses.
pub fn set_token_file_with<E>(
    path:&Path,name:&str,value:&str,vocab:&Vocab,params:&crate::params::Params,
    publish:impl FnOnce(&str,&FileEdit)->Result<(),E>,
)->Result<FileEdit,FileError<E>>{
    let mut publish=Some(publish);
    let mut before=String::new();
    let (mut names,mut target,mut op,mut edit)=(None,None,None,None::<FileEdit>);
    let (mut io,mut ds,mut host)=(String::new(),vec![],None);
    let mut step=0;
    let mut ok=true;
    loop{
        let after=edit.as_ref().map_or(&[][..],|e|e.edited.text.as_bytes());
        step=k::forma_file_step(step,ok,before.as_bytes(),after).unwrap();
        macro_rules! receive{
            ($slot:ident,$call:expr,$err:ident)=>{match $call{
                Ok(x)=>{$slot=Some(x);true},Err(e)=>{$err=e;false}
            }}
        }
        ok=match step{
            0=>return Ok(edit.unwrap()),
            1=>match std::fs::read_to_string(path){Ok(v)=>{before=v;true},Err(e)=>{io=e.to_string();false}},
            2=>receive!(names,EditNames::parse(&before,vocab),ds),
            3=>receive!(target,names.as_ref().unwrap().resolve(name).cloned(),ds),
            4=>receive!(op,target.as_ref().unwrap().set(value),ds),
            5=>receive!(edit,crate::apply_all_with(&before,&[op.take().unwrap()],vocab,params)
                .map(|edited|FileEdit{edited,diff:String::new()}),ds),
            6=>{let e=edit.as_mut().unwrap();e.diff=crate::session::file_diff(&path.to_string_lossy(),&before,&e.edited.text);true},
            7=>match publish.take().unwrap()(&before,edit.as_ref().unwrap()){Ok(())=>true,Err(e)=>{host=Some(e);false}},
            10=>return Err(FileError::File(failure(5,path,path,&io))),
            11=>return Err(FileError::Design(ds)),
            12=>return Err(FileError::Host(host.unwrap())),
            _=>unreachable!()
        }
    }
}
fn refusal(e:FileError<String>)->String{
    let (tag,b)=match e{
        FileError::File(s)=>(10,s.into_bytes()),
        FileError::Design(ds)=>{
            let mut b=vec![];
            for d in ds{
                b.extend(d.line.to_le_bytes());b.extend(d.col.to_le_bytes());
                for s in [d.id,&d.message]{b.extend((s.len() as u32).to_le_bytes());b.extend(s.as_bytes())}
            }
            (11,b)
        }
        FileError::Host(s)=>(12,s.into_bytes())
    };
    crate::text(|dst|k::forma_file_refusal(tag,&b,dst).unwrap())
}
/// Execute a checked edit.
pub fn set_token_file(path:&Path,name:&str,value:&str,vocab:&Vocab,check:impl FnOnce(&str)->Result<(),String>)->Result<FileEdit,String>{
    set_token_file_with(path,name,value,vocab,&crate::params::NONE,|before,edit|{
        let after=&edit.edited.text;
        let mut check=Some(check);
        let mut result=Ok(());
        let mut step=8;
        loop{
            result=match step{
                8=>check.take().unwrap()(after),
                9=>write_file(path,before,after),
                0|12=>return result,
                _=>unreachable!()
            };
            step=k::forma_file_step(step,result.is_ok(),before.as_bytes(),after.as_bytes()).unwrap();
        }
    }).map_err(refusal)
}
/// Run the atomic replacement protocol.
pub fn write_file(path:&Path,before:&str,after:&str)->Result<(),String>{
    let temp=path.with_extension("forma.edit");
    let mut handle=None;
    let mut metadata=None;
    let mut state=0;
    let mut done=Ok(());
    let mut observed=String::new();
    loop{
        state=k::forma_write_step(state,done.is_ok(),metadata.as_ref().is_some_and(std::fs::Metadata::is_file),
            before.as_bytes(),after.as_bytes(),observed.as_bytes()).unwrap();
        done=match state as u32{
            0 if state==0=>return Ok(()),
            0=>return Err(failure((state>>32) as u32,path,&temp,&done.err().map(|e:std::io::Error|e.to_string()).unwrap_or_default())),
            1=>std::fs::symlink_metadata(path).map(|m|metadata=Some(m)),
            2=>std::fs::OpenOptions::new().write(true).create_new(true).open(&temp).map(|f|handle=Some(f)),
            3=>handle.as_mut().unwrap().set_permissions(metadata.as_ref().unwrap().permissions()),
            4=>handle.as_mut().unwrap().write_all(after.as_bytes()),
            5=>handle.as_mut().unwrap().sync_all(),
            6|9=>std::fs::read_to_string(path).map(|s|observed=s),
            7=>std::fs::rename(&temp,path),
            8=>{let _=std::fs::remove_file(&temp);done},
            _=>unreachable!()
        }
    }
}
