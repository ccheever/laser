fn save_count(n: usize) -> u32 {
    assert!(crate::ks::gc_saves_fits(u64::try_from(n).unwrap()).unwrap(), "a length fits in 32 bits");
    u32::try_from(n).unwrap()
}

fn save_loan(n: usize) -> Result<usize,LoadError> {
    if crate::ks::gc_saves_fits(u64::try_from(n).unwrap()).unwrap() {
        Ok(n)
    } else {
        Err(DecodeError::Invalid{at:0,what:"a length within the bytes"}.into())
    }
}

fn input_gate(input:&[u8],tick:u64,version:u32,capsule:bool) -> Result<(),LoadError> {
    let code=crate::ks::gc_saves_input(input,tick,version,capsule,crate::development::DELIVERY,
        cfg!(exact_game_two_contacts),&mut Scratch::<u8,256>::new(if version==3 {save_loan(input.len()+8)?} else {0})).unwrap();
    if code==0 {Ok(())} else {Err(input_error(code,0,0))}
}

fn input_error(code:u32,at:usize,tag:u32) -> LoadError {
    let what=match code {
        1=>return DecodeError::End{at}.into(),
        2=>"a count within the bytes",
        3=>"UTF-8",
        4=>"a bool",
        5..=7=>{
            let ty=crate::data::record_id(&match code {
                5=>crate::ContactSlot::shape(),
                6=>crate::PointerPhase::shape(),
                _=>crate::InputKind::shape()
            });
            return DecodeError::UnknownVariant{ty,tag}.into()
        }
        8=>"the end of the value",
        10=>"held contact slots must be unique, ordered and down",
        16=>"a length within the bytes",
        760=>return LoadError::Content(crate::development::delivery()),
        761=>return LoadError::Content(crate::development::recording()),
        11=>"pending ticks in ascending order, none before the saved tick; queue through Sim::input",
        12=>"at most 256 buffered or queued actions per player; consume or reduce pending presses",
        13=>"held pointer moves for an unrun tick; queue other input through Sim::input",
        14=>"press anchor for a contact that is not held; queue pointer input through Sim::input",
        15=>"duplicate press anchor for one contact; queue pointer input through Sim::input",
        _=>panic!("wire error {code} on typed input"),
    };
    DecodeError::Invalid{at,what}.into()
}

// Short loans use inline storage. The parser requests a larger buffer
// if needed, before any derived ranges become visible.
struct Scratch<T,const N:usize> {
    local:[T;N],
    large:Vec<T>,
    size:usize,
}
impl<T:Copy+Default,const N:usize> Scratch<T,N> {
    fn new(size:usize) -> Self {
        Self {local:[T::default();N],large:if size>N {vec![T::default();size]} else {Vec::new()},size}
    }
}
impl<T,const N:usize> std::ops::Deref for Scratch<T,N> {
    type Target=[T];
    fn deref(&self)->&[T] {
        if self.size<=N {&self.local[..self.size]} else {&self.large}
    }
}
impl<T,const N:usize> std::ops::DerefMut for Scratch<T,N> {
    fn deref_mut(&mut self)->&mut [T] {
        if self.size<=N {&mut self.local[..self.size]} else {&mut self.large}
    }
}
fn saved_ids(len:usize,ids:impl Iterator<Item=u64>)->Scratch<u64,64> {
    let mut dst=Scratch::new(len);
    for (out,id) in dst.iter_mut().zip(ids) { *out=id; }
    dst
}

fn name_loan<'a>(names:impl Iterator<Item=&'a str>)->(Vec<u8>,Vec<crate::ks::GcSavesName>) {
    let mut bytes=Vec::new();
    let rows=names.map(|name|{
        let first=save_count(bytes.len());
        bytes.extend_from_slice(name.as_bytes());
        crate::ks::GcSavesName{first,count:save_count(name.len())}
    }).collect();
    (bytes,rows)
}

// A doubling guess may cross the ABI limit while the actual requirement
// still fits. Give K one last full-width loan, then refuse a larger request.
fn save_capacity(estimate: usize) -> usize {
    estimate.min(u32::MAX as usize)
}

fn save_grow(current: usize, required: usize) -> Result<usize,LoadError> {
    let minimum = save_loan(required.max(current.saturating_add(1)))?;
    Ok(save_capacity(current.saturating_mul(2)).max(minimum))
}

#[cfg(all(test,target_pointer_width="64"))]
#[test]
fn save_loan_boundaries() {
    let limit=u32::MAX as usize;
    for n in [limit-1,limit] {
        assert_eq!(save_count(n) as usize,n);
        assert_eq!(save_loan(n).unwrap(),n);
        assert_eq!(save_capacity(n),n);
    }
    assert_eq!(save_capacity(limit+1),limit);
    assert_eq!(save_grow(limit/2,0).unwrap(),limit-1);
    assert_eq!(save_grow(limit/2+1,0).unwrap(),limit);
    assert_eq!(save_grow(limit-1,limit).unwrap(),limit);
    assert_eq!(save_grow(96,300).unwrap(),300);
    assert!(save_grow(96,limit+1).is_err());
    assert!(save_grow(limit,0).is_err());
    assert!(save_loan(limit+1).is_err());
    assert!(std::panic::catch_unwind(||save_count(limit+1)).is_err());
}
