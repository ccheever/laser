// Keep native indices in the host until a bounded slice is borrowed.
// No page size affects the identity or positions of a journal entry.
use ses_bindings as k;
const PAGE: usize = 1 << 20;
const HASH_PAGE: usize = PAGE;
pub fn wide(size:usize)->bool { size>PAGE }

pub fn hash(data:&[u8])->[u8;64] {
    let mut state=[0;8];
    let mut hex=[0;64];
    let mut at=0;
    loop {
        let stop=(at+HASH_PAGE).min(data.len());
        let last=stop==data.len();
        assert!(k::ses_host_hash(&data[at..stop],at as u64,last,&mut state,&mut hex).unwrap());
        if last { return hex; }
        at=stop;
    }
}

fn scan(a:&[u8],b:Option<&[u8]>,reverse:bool)->usize {
    let limit=b.map_or(a.len(),|s|s.len().min(a.len()));
    let mut at=0;
    while at<limit {
        let n=(limit-at).min(PAGE);
        let span=|size:usize| if reverse {size-at-n..size-at} else {at..at+n};
        let other=b.map_or(&[][..],|s|&s[span(s.len())]);
        let matched=k::ses_host_scan(&a[span(a.len())],other,reverse,b.is_none()).unwrap() as usize;
        assert!(matched<=n);
        at+=matched;
        if matched!=n {break;}
    }
    at
}

pub fn design(a:&str,b:&str)->(usize,usize) {
    let prefix=scan(a.as_bytes(),Some(b.as_bytes()),false);
    let left=a.floor_char_boundary(prefix);
    let suffix=scan(&a.as_bytes()[left..],Some(&b.as_bytes()[left..]),true);
    (left,a.ceil_char_boundary(a.len()-suffix))
}

pub fn comparison<'a>(value:&'a [u8],actual:&'a [u8])->(&'a [u8],&'a [u8]) {
    if !wide(value.len().max(actual.len())) {return (value,actual);}
    let matched=scan(value,Some(actual),false);
    (&value[matched..(matched+1).min(value.len())],&actual[matched..(matched+1).min(actual.len())])
}

pub fn expect(splice:bool,expected:Option<&str>,actual:&str)->u32 {
    let value=expected.unwrap_or_default().as_bytes();
    let (value,actual)=comparison(value,actual.as_bytes());
    k::ses_host_expect(splice,expected.is_some(),value,actual).unwrap()
}

fn append(out:&mut Vec<u8>,data:&[u8],sign:u8,finish:bool) {
    let mut at=0;
    loop {
        let stop=(at+PAGE).min(data.len());
        let pos=out.len();
        let open=pos!=0 && out[pos-1]!=b'\n';
        out.resize(pos+2*(stop-at)+1,0);
        let n=k::ses_host_write(&data[at..stop],sign,open,finish && stop==data.len(),&mut out[pos..]).unwrap();
        assert!(n>=0 && n as usize<=out.len()-pos);
        out.truncate(pos+n as usize);
        if stop==data.len() {break;}
        at=stop;
    }
}

pub fn image(before:&str,after:&str,start:usize,end:usize,captured:Option<&str>)->(String,String,String) {
    let mut old=Vec::new();
    let mut written=Vec::new();
    let stop=after.len()-(before.len()-end);
    append(&mut old,captured.unwrap_or_else(||&before[start..end]).as_bytes(),0,false);
    append(&mut written,&after.as_bytes()[start..stop],0,false);
    (String::from_utf8(old).unwrap(),String::from_utf8(written).unwrap(),
     String::from_utf8(hash(after.as_bytes()).to_vec()).unwrap())
}

pub fn inverse(bytes:&[u8],digest:&str,was:&str,start:usize,end:usize)->Option<(Vec<u8>,Vec<u8>)> {
    let hex=hash(bytes);
    let (a,b)=comparison(&hex,digest.as_bytes());
    if k::ses_host_expect(true,true,a,b).unwrap()!=0 {return None;}
    let text=std::str::from_utf8(bytes).ok()?;
    let first=start-scan(text[..start].as_bytes(),None,true);
    let last=if text[..end].ends_with('\n') {end} else {end+scan(&bytes[end..],None,false)};
    let mut after=Vec::new();
    let mut diff=Vec::new();
    let inputs=[bytes,was.as_bytes()];
    for part in 0..7 {
        let row=k::ses_host_window(part,bytes.len() as u64,start as u64,end as u64,
            first as u64,last as u64,was.len() as u64).unwrap();
        let input=inputs[row.source as usize];
        let out=if row.sign==0 {&mut after} else {&mut diff};
        append(out,&input[row.start as usize..row.stop as usize],row.sign,row.finish);
    }
    Some((after,diff))
}

// Ask the normal formatter for a sequence of literals and field slots.
// Only the template is scanned. A control byte in a payload is data.
pub fn message(kind:u32,a:&str,b:&str,detail:Option<&str>,start:u64,end:u64)->String {
    let fields=[a,b,detail.unwrap_or_default()];
    let mut template=[0;256];
    let n=k::ses_host_refusal(kind,b"\x01",b"\x02",b"\x03",start,end,detail.is_some(),&mut template).unwrap();
    let mut out=Vec::new();
    for &slot in &template[..n as usize] {
        match slot {
            1..=3 => append(&mut out,fields[slot as usize-1].as_bytes(),0,false),
            byte => out.push(byte),
        }
    }
    String::from_utf8(out).unwrap()
}

pub fn direct(bytes:&[u8],digest:&str,was:&str,start:usize,end:usize)->Option<(Vec<u8>,Vec<u8>)> {
    let mut after=vec![0;bytes.len().saturating_sub(end-start)+was.len()];
    let mut diff=vec![0;4*bytes.len()+2*was.len()+4];
    let count=k::ses_host_inverse(bytes,digest.as_bytes(),was.as_bytes(),start as u32,(end-start) as u32,
        &mut after,&mut diff).unwrap();
    if count == -3 {
        let text=std::str::from_utf8(bytes).unwrap();
        let _=&text[..start];
        let _=&text[..end];
        unreachable!();
    }
    if count<0 {return None;}
    diff.truncate(count as usize);
    Some((after,diff))
}
