        let prop=match prop_code{
            0=>Property::Translate,1=>Property::Scale,2=>Property::Rotate,
            3=>Property::Opacity,4=>Property::Height,_=>Property::Translate,
        };
        let value=Value::new(x,y);
        if !k::ah_gestures_observe_style(prop_code,x.to_bits(),y.to_bits(),self.runtime.height_program_nodes().contains(&node),
            self.engine.is_held(node,prop),self.engine.target(node,prop)==Some(value)).unwrap(){return false}
