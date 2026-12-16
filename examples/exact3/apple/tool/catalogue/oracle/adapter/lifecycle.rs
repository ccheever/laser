use super::*;
use std::{io::{self,Read},fs::{File,OpenOptions},sync::Mutex};

// Only these constants appear in paths or the original test API.
pub(super) const MAX_BYTES:u64=8589934592;
const ARCHIVE:&str="archive.a";
const CHECKSUM:&str="sha256";

fn store_text(kind:u32,path:&Path,key:&str,before:&str,after:&str,reason:&str)->String {
    store_bytes(kind,path,key.as_bytes(),before,after,reason)
}

fn store_bytes(kind:u32,path:&Path,key:&[u8],before:&str,after:&str,reason:&str)->String {
    let path=path.display().to_string();
    let mut dst=Vec::new();
    loop {
        let n=at_bridge::at_store_message(kind,path.as_bytes(),key,before.as_bytes(),
            after.as_bytes(),reason.as_bytes(),&mut dst).unwrap();
        if n<0 {dst.resize((-n) as usize,0);continue}
        assert!(n>0);
        assert_eq!(dst.len(),n as usize);
        return String::from_utf8(dst).unwrap();
    }
}

pub(super) fn record(entry:&Path,checksum:&str)->io::Result<String> {
    let name=entry.file_name().unwrap().as_encoded_bytes();
    let kind=at_bridge::at_store_key(name).unwrap();
    let text=store_bytes(kind,entry,name,"",checksum,"");
    match kind {
        0=>Ok(text),
        7=>Err(io::Error::other(text)),
        _=>unreachable!(),
    }
}

pub(super) struct Store {
    pub(super) root:PathBuf,
    state:Mutex<[u64;3]>,
}

impl Store {
    pub(super) fn new(root:PathBuf,bytes:u64)->Self {
        let mut state=[0;3];
        assert!(at_bridge::at_store_new(0,bytes,&mut state).unwrap());
        Self{root,state:Mutex::new(state)}
    }
    fn row(&self)->[u64;3] {*self.state.lock().unwrap()}

    pub(super) fn machine()->Result<Self> {
        let (root,bytes)=machine_root(cfg!(target_os="macos"),|key|std::env::var_os(key))?;
        Ok(Self::new(root,bytes))
    }

    pub(super) fn publication(&self,key:&str)->Publication<'_> {
        let mut token=[0;2];
        let mut file=None;
        let mut answer=Ok(());
        let mut step=0;
        loop {
            step=at_bridge::at_store_publish(&self.row(),step,0,answer.is_ok(),&mut token).unwrap();
            answer=match step {
                0=>break,
                1=>fs::create_dir_all(&self.root),
                2=>lock(&build_lock(&self.root,key)).map(|f|file=Some(f)),
                3=>{self.disable(answer.unwrap_err());break},
                _=>unreachable!(),
            };
        }
        Publication{store:self,token,file}
    }

    #[cfg(test)]
    pub(super) fn restore(&self,key:&str,destination:&Path,build:impl FnOnce()->Result<PathBuf>)->Result<bool> {
        let publication=self.publication(key);
        let hit=publication.restore(key,destination,build)?;
        publication.commit_after(key,destination,hit)?;
        Ok(hit)
    }

    pub(super) fn disable(&self,reason:impl std::fmt::Display) {
        let report=at_bridge::at_store_disable(&mut *self.state.lock().unwrap()).unwrap();
        if report {eprintln!("{}",store_text(1,&self.root,"","","",&reason.to_string()));}
    }

    fn read_entry(&self,entry:&Path,destination:&Path)->io::Result<bool> {
        let mut lease=None;
        let mut answer=false;
        let mut step=0;
        loop {
            step=at_bridge::at_store_read(step,answer).unwrap();
            match step {
                1=>lease=Some(lock(&self.root.join("store.lock"))?),
                2=>answer=entry.try_exists()?,
                3=>answer=check(entry)?.is_some(),
                4=>transfer(&entry.join(ARCHIVE),destination)?,
                5=>eprintln!("{}",store_text(2,entry,"","","","")),
                6|7=>{drop(lease);return Ok(step==7)},
                _=>unreachable!(),
            }
        }
    }

    // PRUNE
}

pub(super) struct Publication<'a> {
    store:&'a Store,
    token:[u32;2],
    file:Option<File>,
}

impl Drop for Publication<'_> {
    fn drop(&mut self) {
        let released=at_bridge::at_store_release(&mut self.token).unwrap();
        match released {
            u32::MAX=>assert!(self.file.is_none()),
            0=>drop(self.file.take().unwrap()),
            _=>unreachable!(),
        }
    }
}

struct Pending(PathBuf,[u32;1]);
impl Pending {
    fn new(path:PathBuf)->Self {
        let mut guard=[u32::MAX];
        assert_eq!(at_bridge::at_store_cleanup(&mut guard,true).unwrap(),1);
        Self(path,guard)
    }
}
impl Drop for Pending {
    fn drop(&mut self) {
        if at_bridge::at_store_cleanup(&mut self.1,false).unwrap()==1 {
            let _=fs::remove_dir_all(&self.0);
        }
    }
}

impl Publication<'_> {
    pub(super) fn restore(&self,key:&str,destination:&Path,build:impl FnOnce()->Result<PathBuf>)->Result<bool> {
        restore_job(Some(self),key,destination,build)
    }

    pub(super) fn commit(&self,key:&str,archive:&Path)->Result<()> {
        self.commit_after(key,archive,false)
    }

    fn commit_after(&self,key:&str,archive:&Path,hit:bool)->Result<()> {
        let root=&self.store.root;
        let entry=root.join(key);
        let staging=root.join(".pending");
        let (mut lease,mut cleanup)=(None,None);
        let (mut before,mut after)=(String::new(),String::new());
        let mut size=0;
        let mut step=0;
        let mut answer:io::Result<()>=Ok(());
        loop {
            step=at_bridge::at_store_commit(&self.store.row(),&self.token,hit,step,answer.is_ok(),
                size,before.as_bytes(),after.as_bytes()).unwrap();
            answer=match step {
                0=>{drop(lease);return Ok(())},
                1=>lock(&root.join("store.lock")).map(|f|lease=Some(f)),
                2=>check(&entry).map(|s|before=s.unwrap_or_default()),
                3=>digest(archive).map(|s|after=s),
                4=>remove_if_present(&entry),
                5=>fs::metadata(archive).map(|m|size=m.len()),
                6=>remove_if_present(&staging),
                7=>fs::create_dir(&staging).map(|()|cleanup=Some(Pending::new(staging.clone()))),
                8=>transfer(archive,&staging.join(ARCHIVE)),
                9=>record(&entry,&after).and_then(|text|fs::write(staging.join(CHECKSUM),text)),
                10=>remove_if_present(&entry),
                11=>self.store.prune(size),
                12=>rename_store(&staging,&entry),
                13|14=>{drop(cleanup.take());continue},
                15=>{self.store.disable(answer.unwrap_err());return Ok(())},
                16=>return Err(store_text(3,archive,"","","",&answer.unwrap_err().to_string()).into()),
                17=>return Err(store_text(4,archive,key,&before,&after,
                    &answer.err().map_or_else(String::new,|e|e.to_string())).into()),
                _=>unreachable!(),
            };
        }
    }
}

pub(super) fn activate_catalogue(pending:&Path,publication:&Path)->Result<()> {
    rename_store(pending,publication).map_err(|e|store_text(5,publication,"","","",&e.to_string()).into())
}

pub(super) fn build_into(destination:&Path,build:impl FnOnce()->Result<PathBuf>)->Result<()> {
    restore_job(None,"",destination,build).map(drop)
}

fn restore_job(publication:Option<&Publication<'_>>,key:&str,destination:&Path,
               build:impl FnOnce()->Result<PathBuf>)->Result<bool> {
    let state=publication.map(|p|p.store.row());
    let token=publication.map_or(&[][..],|p|&p.token[..]);
    let mut job=[0;5];
    let mut builder=Some(build);
    let mut result:Option<Result<PathBuf>>=None;
    let mut action=0;
    let mut status=0;
    let mut path=u32::MAX;
    let mut failure:Option<io::Error>=None;
    loop {
        assert!(at_bridge::at_store_restore(state.as_ref().map_or(&[][..],|r|&r[..]),token,
            action,status,path,&mut job).unwrap());
        action=job[3];
        status=match action {
            0=>return match job[4] {
                1=>Ok(true),
                2=>Ok(false),
                3=>Err(result.unwrap().unwrap_err()),
                4=>Err(store_text(6,destination,"","","",&failure.take().unwrap().to_string()).into()),
                _=>unreachable!(),
            },
            1=>{
                let store=publication.unwrap().store;
                match store.read_entry(&store.root.join(key),destination) {
                    Ok(hit)=>hit as u32,Err(e)=>{failure=Some(e);2}
                }
            },
            2=>{
                assert_eq!(job[0],0);
                let call=builder.take().unwrap()();
                let code=call.is_err() as u32;
                result=Some(call);
                path=2;
                code
            },
            3=>{
                assert_eq!((job[1],job[2]),(1,2));
                match transfer(result.as_ref().unwrap().as_ref().unwrap(),destination) {
                    Ok(())=>0,Err(e)=>{failure=Some(e);1}
                }
            },
            4=>{publication.unwrap().store.disable(failure.take().unwrap());0},
            _=>unreachable!(),
        };
    }
}
