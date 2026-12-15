from pathlib import Path

def patch(src):
    p=src/'pixel.rs'
    s=p.read_text()
    s=s[:s.index('#[derive(Clone')]+Path(__file__).with_suffix('.rs').read_text()+s[s.index('pub(crate) struct PixelState'):]
    s=s[:s.index('        let allow_integer')]+'''
        let rqt=crate::g2::g2_pixel_register(
            crate::has_fault(faults,Fault2d::FractionalScale),
            crate::has_fault(faults,Fault2d::BilinearPlacement),
            crate::has_fault(faults,Fault2d::ParallaxZ)).unwrap();
        let write=Self::write_view;
        #[cfg(debug_assertions)]
        let write=if rqt&4!=0 {Self::write_view_z} else {write};
        let binding=(rqt>>8)&255;
        r.shader_part(binding,&[]);
        r.pixel_view([self.options.grid[0],self.options.grid[1]],rqt&1!=0,rqt&2!=0,Some((binding,(rqt>>16) as usize,write)));
        false
    }
''' +s[s.index('    #[cfg(not(exact_baked_shaders))]'):]
    s=s.replace('!crate::has_fault(faults, Fault2d::BilinearPlacement)','crate::g2::g2_pixel_register(false,crate::has_fault(faults,Fault2d::BilinearPlacement),false).unwrap()&2!=0')
    s=s[:s.index('        if crate::has_fault(faults, Fault2d::NoParallax)')]+'''
        f32::from_bits(crate::g2::g2_parallax(layer as u16 as u32,&self.options.table(),
            crate::has_fault(faults,Fault2d::NoParallax)).unwrap())
    }
''' +s[s.index('    fn report('):]
    s=s[:s.index('        match layers {')]+'''
        match crate::g2::g2_pixel_report(layers.is_some()).unwrap(){
            2=>layers.unwrap().report(view,out,true),
            1=>report(view,out,&()),
            _=>unreachable!(),
        }
        true
    }
}
''' +s[s.index('pub(crate) fn report<'):]
    p.write_text(s[:s.index('    let ([x0,')]+'''
    let (bounds,layer,tint,factor)=source.bounds(posed)?;
    let anchor=posed.pose.transform(Vec3::ZERO);
    crate::report::project(crate::report::corners(bounds),|p|
        view.project_2d(posed.pose.transform(p),anchor,factor,true,false),layer,tint)
}
''')
