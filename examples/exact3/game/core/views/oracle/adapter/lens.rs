        let (perspective,value,near,shift)=match *self{
            Self::Orthographic{height,shift} => (false,height,0.,shift),
            Self::Perspective{fov_y,near,shift} => (true,fov_y,near,shift),
        };
        let reason=crate::kv::gc_views_lens(perspective,value,near,shift.x,shift.y).unwrap();
        let (name,value,repair)=match reason{
            0=>return,
            1=>("height",value,"a finite height > 0"),
            2=>("fov_y",value,"a finite fov_y in (0, pi)"),
            3=>("near",near,"a finite near > 0"),
            4=>("shift.x",shift.x,"a finite shift.x offset"),
            5=>("shift.y",shift.y,"a finite shift.y offset"),
            _=>unreachable!(),
        };
        #[cfg(all(target_arch = "wasm32", not(debug_assertions)))]
        {
            let _ = (name, value, repair);
            panic!("E0001");
        }
        #[cfg(not(all(target_arch = "wasm32", not(debug_assertions))))]
        panic!("lens {name}={value}: use {repair}");
