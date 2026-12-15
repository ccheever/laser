#[cfg(any(test,feature="observe"))]
let (capacity,only)=(self.slot as u32,self.seed==super::Seed::SlotOnly);
#[cfg(not(any(test,feature="observe")))]
let (capacity,only)=(0,false);
let numbers=self.files.keys().copied().collect::<Vec<_>>();
let before=self.listed.files().map(|f|f.number).collect::<Vec<_>>();
let open=self.streams.map(|s|s.open.map_or(u64::MAX,u64::from));
let mut chosen=vec![0;numbers.len()];
let n=crate::k::sw_list_select(&numbers,&before,dead,&open,capacity,only,&mut chosen).unwrap();
if n==0 {return Ok(Tree::default())}
let listed=chosen[..n as usize].iter().map(|&i|self.files[&numbers[i as usize]]).collect::<Vec<_>>();
let emptying=self.emptying().map_or(u64::MAX,u64::from);
let moving=|file:u32|crate::k::sw_list_moving(dead,emptying,file,false).unwrap();
