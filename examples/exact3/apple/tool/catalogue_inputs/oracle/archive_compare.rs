#![allow(dead_code)]
#[path="adapter/bridge.rs"] mod at_ci;
mod linked {
    include!("adapter/archive.rs");
    pub(super) fn rows(sim:bool)->Vec<Vec<String>>{archive_recipes(sim)}
    pub(super) fn flags(s:&str, images:bool)->Vec<&'static str>{
        let mut f=Vec::new();
        catalogue_flags(&mut f,s,images);
        f
    }
    pub(super) fn push(flags:&[&str])->Vec<String>{
        let mut a=vec![String::from("initial")];
        push_rustflags(&mut a,flags);
        a
    }
    pub(super) fn archive(prefix:bool,t:&str,d:&str,p:&str)->Vec<String>{
        if prefix {rust_archive_args(t,d,p)} else {rust_archive_in(t,d,p)}
    }
}
mod reference {
    include!(concat!(env!("W"),"/archive_support.rs"));
    include!(concat!(env!("RUST_TREE"),"/apple/tool/src/build/archive_recipes.rs"));
    pub(super) fn rows(sim:bool)->Vec<Vec<String>>{archive_recipes(sim)}
    pub(super) fn flags(s:&str, images:bool)->Vec<&'static str>{
        let mut f=Vec::new();
        catalogue_flags(&mut f,s,images);
        f
    }
    pub(super) fn push(flags:&[&str])->Vec<String>{
        let mut a=vec![String::from("initial")];
        push_rustflags(&mut a,flags);
        a
    }
    pub(super) fn archive(prefix:bool,t:&str,d:&str,p:&str)->Vec<String>{
        if prefix {rust_archive_args(t,d,p)} else {rust_archive_in(t,d,p)}
    }
}
fn verify_name(s:&str,images:bool){
    let f=reference::flags(s,images);
    let g=linked::flags(s,images);
    assert_eq!(f,g,"name={s:?} images={images}");
    assert_eq!(reference::push(&f),linked::push(&g),"flags={f:?}");
}
fn verify_archive(prefix:bool,t:&str,d:&str,p:&str){
    let expected=reference::archive(prefix,t,d,p);
    let actual=linked::archive(prefix,t,d,p);
    assert!(expected==actual,"archive prefix={prefix}, lengths {:?}, input heads {:?}",
        [t.len(),d.len(),p.len()],[t,d,p].map(|x|x.chars().take(128).collect::<String>()));
}
fn fixed()->usize {
    let mut n=0;
    for sim in [false,true] {
        let rust=reference::rows(sim);
        assert_eq!(rust.len(),50);
        assert_eq!(rust,linked::rows(sim));
        n+=rust.len();
    }
    for s in ["","-images","images","rust","rust-vectors","rust-vectorsX","rust-vectors-images-images",
              "rust-admission-images","rust-vectors-admission","RUST-NATIVE","rust-native\0",
              "rust-native-image","rust-nativé","-images-images","rust-vectors-native-images",
              "rust-typography ","rust-vectors-images",&format!("{}-images","x".repeat(100000)),
              &format!("rust-vectors{}","x".repeat(1048576))] {
        for images in [false,true] {verify_name(s,images);n+=1}
    }
    for (t,d,p) in [("","",""),("a b","/foo bar","x"),("中","かな","é"),
                     ("t","d",&"a".repeat(389)),("t","d",&"b".repeat(390)),("t","d",&"c".repeat(391)),
                     ("t",&"d".repeat(1048576),"p"),("'","\n","a,b"),
                     ("t\0u","d","p"),("t","d\0","p"),("t","d","\0")] {
        for prefix in [false,true] {verify_archive(prefix,t,d,p);n+=1}
    }
    for words in [vec![],vec![""],vec!["",""],vec!["a"],vec!["--cfg","x"],vec!["it's"],
                  vec![&"x".repeat(600)],vec!["flag";1000],vec!["a\0b"],vec!["\0"],vec!["","x",""]] {
        assert_eq!(reference::push(&words),linked::push(&words),"words={words:?}"); n+=1;
    }
    for len in [65535,65536,65537,131071] {
        let wide=format!("{}🌲\0","x".repeat(len));
        verify_archive(true,&wide,&wide,&wide);
        assert_eq!(reference::push(&["",&wide,""]),linked::push(&["",&wide,""]));
        n+=2;
    }
    n
}
struct Rng(u64);
impl Rng {
    fn next(&mut self,n:usize)->usize{
        self.0^=self.0<<13;
        self.0^=self.0>>7;
        self.0^=self.0<<17;
        self.0 as usize % n
    }
    fn text(&mut self)->String{
        let alphabet=['a','z','-','0','\0','\t','\n','\'','"',',','[',']','\\','é','漢','👍',' '];
        (0..self.next(41)).map(|_|alphabet[self.next(alphabet.len())]).collect()
    }
}
fn generated()->usize{
    let mut gen=Rng(0xd8423b3f);
    let mut checked=0;
    for i in 0..1_200_000 {
        let mut name=String::from(["","rust","rust-vector","rust-vectors","rust-vectors-","RUST"][gen.next(6)]);
        name.push_str(["","-native","-admission","-typography","-other","-nativé","-vectors"][gen.next(7)]);
        for _ in 0..gen.next(3){name.push_str("-images")}
        if gen.next(4)==0 {name.push_str(&gen.text())}
        verify_name(&name,gen.next(2)==0); checked+=2;
        if i<1_000_000 {
            let (t,d,mut p)=(gen.text(),gen.text(),gen.text());
            if i%50==0 {p="x".repeat(400+gen.next(40))}
            for prefix in [false,true]{verify_archive(prefix,&t,&d,&p); checked+=1}
            let words:Vec<_>=(0..gen.next(7)).map(|_|gen.text()).collect();
            let flags:Vec<_>=words.iter().map(String::as_str).collect();
            assert_eq!(reference::push(&flags),linked::push(&flags),"flags={flags:?}");
            checked+=1;
        }
    }
    checked
}
fn main(){
    if std::env::args().any(|s|s=="large"){
        let n=1usize<<32;
        let big=String::from_utf8(vec![0;n]).unwrap();
        verify_name(&big,false);
        verify_archive(false,"t","d",&big);
        println!("{n}");
        return
    }
    let n=fixed();
    let mut offset=0;
    let page=vec![0;65536];
    while offset<1u64<<32 {
        let next=at_ci::at_catalogue_part(offset,1u64<<32,&page).unwrap();
        assert_eq!(next,offset+page.len() as u64);
        offset=next;
    }
    println!("{n} {} {offset}",generated());
}
