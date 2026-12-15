pub fn encode_wire(enter:&[WireAnim],exit:&[WireAnim])->Result<Vec<u8>,&'static str>{
    let input=anims(enter,exit);
    buffers(input.len(),|d,_|k::scene_motion(&input,true,d).unwrap())
}
pub fn encode_base64_wire(enter:&[WireAnim],exit:&[WireAnim])->Result<String,&'static str>{
    let input=anims(enter,exit);
    Ok(String::from_utf8(buffers(input.len(),|d,w|k::scene_effect_wire(&input,true,true,w,d).unwrap())?).unwrap())
}
impl Output<'_>{
    fn easing(&mut self)->WireEasing{
        use WireEasing::*;
        match self.word(){
            0=>Linear,1=>Ease,2=>EaseIn,3=>EaseOut,4=>EaseInOut,
            5=>CubicBezier{x1:self.scalar(),y1:self.scalar(),x2:self.scalar(),y2:self.scalar()},
            _=>unreachable!()
        }
    }
    fn animations(&mut self,n:u32)->Vec<WireAnim>{
        let mut list=Vec::new();
        for _ in 0..n{
            let name=self.text();
            let (duration_ms,delay_ms,iterations)=(self.scalar(),self.scalar(),self.scalar());
            let (direction,fill_mode,flags)=(self.word() as u8,self.word() as u8,self.word());
            let easing=self.easing();
            let mut stops=Vec::new();
            for _ in 0..self.word(){
                let offset=self.scalar();
                let easing=(self.word()!=0).then(||self.easing());
                let mask=self.word();
                stops.push(WireStop{offset,easing,opacity:(mask&1!=0).then(||self.scalar()),
                    translate:(mask&2!=0).then(||core::array::from_fn(|_|self.scalar())),
                    scale:(mask&4!=0).then(||self.scalar()), rotate:(mask&8!=0).then(||self.scalar()),
                    background:(mask&16!=0).then(||[self.word(),self.word()])});
            }
            list.push(WireAnim{name,duration_ms,delay_ms,iterations,direction,fill_mode,
                infinite:flags&1!=0,paused:flags&2!=0,easing,stops});
        }
        list
    }
}
fn unpack(data:Vec<u8>)->(Vec<WireAnim>,Vec<WireAnim>){
    let mut b=Output(&data);
    let (a,z)=(b.word(),b.word());
    let lists=(b.animations(a),b.animations(z));
    assert!(b.0.is_empty());
    lists
}
pub fn decode_wire(input:&[u8])->Result<(Vec<WireAnim>,Vec<WireAnim>),&'static str>{
    Ok(unpack(buffers(input.len(),|d,_|k::scene_motion(input,false,d).unwrap())?))
}
pub fn decode_base64_wire(input:&str)->Result<(Vec<WireAnim>,Vec<WireAnim>),&'static str>{
    Ok(unpack(buffers(input.len(),|d,w|k::scene_effect_wire(input.as_bytes(),true,false,w,d).unwrap())?))
}
