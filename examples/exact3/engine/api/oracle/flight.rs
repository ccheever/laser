// Only the external producer is a test double. The oracle includes the
// pinned check_flight, acknowledge and refuse methods verbatim.
mod flight {
    use exact_engine_api::*;
    use exact_scene as scene;
    struct Producer { header:Acknowledgement, ok:bool, calls:u32 }
    impl Producer {
        fn acknowledge(&mut self,a:&Acknowledgement)->Result<(),()>{
            assert_eq!(a.session,self.header.session);
            assert_eq!(a.revision,self.header.revision);
            assert_eq!(a.generation,self.header.generation);
            self.calls=256;
            self.ok.then_some(()).ok_or(())
        }
        fn refused(&mut self){self.calls=257}
    }
    struct ImageProducer { inner:Producer, taken:bool }
    impl ImageProducer {fn snapshot(&self)->&Producer{&self.inner}}
    struct ImageScene { producer:ImageProducer, dialog_flight:Option<()> }
    impl ImageScene {
        fn session(&self)->u64{self.producer.inner.header.session}
        // STOCK
    }
    pub fn vectors(){
        for i in 0..64 {
            let taken=i&1!=0;
            let refuse=i&2!=0;
            let ok=i&4!=0;
            let a=Acknowledgement::new(11+(i>>3&1),17+(i>>4&1),23+((i>>5&1) as u32));
            let inner=Producer{header:Acknowledgement::new(11,17,23),ok,calls:0};
            let mut scene=ImageScene{producer:ImageProducer{inner,taken},dialog_flight:Some(())};
            let v=if refuse {scene.refuse(a)}else{scene.acknowledge(a)};
            let call=scene.producer.inner.calls;
            let request=if call==0{v as u32}else{call};
            println!(r#"pub fn test_ea_flight_{i}() -> bool:
	facets no_gc
	var flight=EaFlight(header: EaAcknowledgement(session: 11, revision: 17, generation: 23), taken: {taken}, dialog: true)
	let a=EaAcknowledgement(session: {}, revision: {}, generation: {})
	let request=ea_flight_request(flight:, a:, refuse: {refuse})
	if request!={request}: return false
	if ea_finish_flight(edit flight:, request:, success: {ok})!={}: return false
	return flight.taken=={} and flight.dialog=={}
"#,a.session,a.revision,a.generation,v as u32,scene.producer.taken,scene.dialog_flight.is_some());
        }
    }
}
