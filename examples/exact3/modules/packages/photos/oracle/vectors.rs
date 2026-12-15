use exact_pkg_photos::*;
include!("common.rs");
fn main() {
    reducers();
    policies();
    let tests=include_str!("../src/tests.rs");
    let mut paths:Vec<_>=tests.split('"').filter(|s|s.starts_with("content://")||s.starts_with("file://")).map(String::from).collect();
    let mut seed=101u32;
    for i in 0..16 {
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        paths.push(format!("content://media/external/video/media/{seed}"));
        paths.push(format!("content://media/external/images/media/{i}x"));
    }
    paths.extend(["","content://media/external/images/media/","content://media/picker//com.android.providers.media.photopicker/media/42"].map(String::from));
    for (i,path) in paths.iter().enumerate(){
        let k=match validate_android_media_uri(path) {
            Ok(MediaKind::Image)=>1,Ok(MediaKind::Video)=>2,
            Err(PhotosError::UnsafeMediaUri(s)) if s==*path=>0,_=>panic!()
        };
        println!("pub fn test_uri{i}() -> bool:\n\treturn ph_validate_android_media_uri(b{path:?})=={k}");
    }
}
fn policies(){
 use native::*;
 for (i,s) in ALLOWED_IMAGE_MIMES.iter().chain(ALLOWED_VIDEO_MIMES).copied().chain([" IMAGE/JPEG ","image/svg+xml","text/html","application/javascript",""]).enumerate(){
 for (j,(size,images,videos)) in [(1024,true,true),(0,true,true),(1025,true,true),(1,false,false)].into_iter().enumerate(){
 let p=PickPolicy{max_bytes_per_item:1024,allow_images:images,allow_videos:videos,..Default::default()};
 let (tag,text)=match validate_mime_and_size(s,size,&p){
 Ok(k)=>(k as u64+1,s.trim().to_ascii_lowercase()),Err(PhotosError::UnsupportedMime(e))=>(3,e),Err(PhotosError::FileTooLarge{..})=>(4,String::new()),_=>panic!()};
 let n=text.len();let code=(tag<<32)+n as u64;
 println!("pub fn test_mime{i}_{j}() -> bool:\n\tvar dst: FixedArray[u8,128]=fixed_new()\n\tif ph_mime(s: b{s:?}, size: {size}, limit: 1024, images: {images}, videos: {videos}, edit dst: dst.as_mut_slice())!={code}: return false\n\tlet data=dst.as_slice()\n\treturn base_compare(a: data.take({n}), b: b{text:?})==0");
 }}
 let mut sess=PhotosSession::default();
 println!("pub fn test_load() -> bool:\n\tvar s: FixedArray[u64,10]=fixed_new()");
 for id in [3,1,3,2]{
 sess.begin_load(id,None).unwrap();
 println!("\tif ph_load(edit q: s.as_mut_slice(), op: 1, id: {id}, given: false, uri: b\"\")!=0: return false\n\tif s[1]!={}: return false",sess.in_flight_count())
 }
 for id in [1,1,2]{println!("\tif ph_load(edit q: s.as_mut_slice(), op: 2, id: {id}, given: false, uri: b\"\")!={}: return false",sess.cancel_load(id)as u32)}
 sess.destroy();assert_eq!(sess.begin_load(2,None),Err(PhotosError::Destroyed));
 println!("\tif ph_load(edit q: s.as_mut_slice(), op: 4, id: 0, given: false, uri: b\"\")!=0: return false\n\treturn ph_load(edit q: s.as_mut_slice(), op: 1, id: 2, given: false, uri: b\"\")==2");
}
