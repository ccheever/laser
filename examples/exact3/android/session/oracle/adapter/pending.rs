mod queue {
    include!(env!("ANDROID_QUEUE"));
}
use exact_motion::gesture::{GestureCommitKind,ReorderDropCommit};
include!(env!("ANDROID_COMMIT_ROW"));

struct Queue<T>(queue::host::Session,core::marker::PhantomData<T>);
impl<T> Queue<T> {
    fn new()->Self {
        let mut q=queue::host::Session::new(1).unwrap();
        q.create(0).unwrap();
        Self(q,core::marker::PhantomData)
    }
    fn detach(&mut self,node:u64){self.0.remove(0,false,node).unwrap();}
    fn drain(&mut self,mut unpack:impl FnMut([u64;13],Vec<u8>)->T)->Vec<T>{
        let result=(0..self.0.count(0).unwrap()).map(|i|{
            let mut row=[0;13];
            assert!(self.0.read(0,i,&mut row).unwrap());
            let mut text=vec![0;usize::try_from(row[8..12].iter().sum::<u64>()).unwrap()];
            assert!(self.0.strings(0,i,&mut text).unwrap());
            unpack(row,text)
        }).collect();
        self.0.remove(0,true,0).unwrap();
        result
    }
}
impl Queue<HapticCue> {
    fn push(&mut self,cue:&HapticCue){
        assert!(self.0.enqueue(0,cue.node,cue.kind as u32,&[0;6],&[],&[],&[],&[],false).unwrap());
    }
    fn take(&mut self)->Vec<HapticCue>{
        use HapticKind::*;
        self.drain(|row,_|HapticCue{node:row[0],kind:[Selection,ImpactLight,ImpactMedium,Commit][row[1] as usize]})
    }
}
impl Queue<GestureCommit> {
    fn push(&mut self,commit:&GestureCommit){
        let row=CommitRow::new(&commit.kind);
        let [a,b,c,d]=row.strings.map(str::as_bytes);
        assert!(self.0.enqueue(0,commit.node,row.tag,&row.values.map(f64::to_bits),a,b,c,d,row.has_before).unwrap());
    }
    fn take(&mut self)->Vec<GestureCommit>{
        use GestureCommitKind::*;
        self.drain(|r,text|{
            let [x,y,scale,vx,vy,vscale]=[r[2],r[3],r[4],r[5],r[6],r[7]].map(f64::from_bits);
            let kind=match r[1] {
                0=>SwipeRight,1=>SwipeLeft,
                2=>DetentRelease{target:x,velocity:y},3=>HeightRelease{height:x,velocity:y},
                4=>TransformRelease{x,y,scale,vx,vy,vscale},5=>DoubleTap,6=>LongPress,
                7=>PanRelease{vx:x,vy:y},
                8=>{
                    let mut bytes=&text[..];
                    let [item_key,before,from_list_id,to_list_id]=[r[8],r[9],r[10],r[11]].map(|n|{
                        let (field,rest)=bytes.split_at(usize::try_from(n).unwrap());
                        bytes=rest;
                        String::from_utf8(field.to_vec()).unwrap()
                    });
                    ReorderDrop(Box::new(ReorderDropCommit{item_key,before_key:(r[12]!=0).then_some(before),from_list_id,to_list_id}))
                }
                _=>unreachable!()
            };
            GestureCommit{node:r[0],kind}
        })
    }
}
