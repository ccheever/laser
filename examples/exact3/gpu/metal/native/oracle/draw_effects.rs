fn main() {
    // draw
    {
        let resources = Resources(Box::new(1usize));
        let enc = Encoder(Cell::new(None));
        adapter::draw(&enc,(),&Command::Draw(0..4,0..1),None,None,&resources);
        assert_eq!(enc.0.take().unwrap().1,5,"stock result: draw");
    }
    // texture
    {
        let d=Device(Cell::default());
        let desc=TextureDesc{format:0,layers:2,samples:SampleCount::One,usage:TextureUsage(1),size:Size{width:4,height:4}};
        adapter::texture(&d,&desc,1);
        assert_eq!(d.0.get().1,3,"stock result: texture");
    }
    // load_clamp_pipeline
    {
        let d=Device(Cell::default());
        COUNT.set(0);
        FAIL.set(5);
        assert!(adapter::load_clamp_pipeline(&d,&[],"kernel").is_err(),"stock result: load_clamp_pipeline");
    }
}
