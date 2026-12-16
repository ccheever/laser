pub(crate) fn defaults(slug:&str) -> MacosAppConfig {
    let mut nums=[0;9];
    let mut fields=[0;32];
    let n=k::mac_defaults(&mut nums,&mut fields).unwrap() as usize;
    let text=std::str::from_utf8(&fields[..n]).unwrap();
    let mut items=text.split(char::from(0)).map(str::to_owned);
    let mut id=vec![0;slug.len()+13];
    let len=k::mac_bundle_id(slug.as_bytes(),&mut id).unwrap() as usize;
    id.truncate(len);
    MacosAppConfig {
        name:slug.to_owned(), bundle_id:String::from_utf8(id).unwrap(),
        version:items.next().unwrap(), build_number:items.next().unwrap(),
        minimum_os:items.next().unwrap(), start_url:items.next().unwrap(),
        window:exact_macos::WindowConfig {
            width:f64::from_bits(nums[0]), height:f64::from_bits(nums[1]),
            min_width:f64::from_bits(nums[2]), min_height:f64::from_bits(nums[3]),
            keep_running:nums[7]!=0,
        },
        accessory:nums[4]!=0, worker_engine:nums[5]!=0, store:nums[6]!=0,
        explicit_otp_autofill:nums[8]!=0, workspace:None, store_sources:Vec::new(),
        launch:Vec::new(), url_schemes:Vec::new(),
    }
}
