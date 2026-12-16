"""Translate a single borrowed image and a foreign pixel writer at the GPU boundary."""
def install(src):
    def rewrite(file,old,new):
        p=src/(file+'.rs')
        s=p.read_text()
        assert s.count(old)==1,(p,old)
        p.write_text(s.replace(old,new))

    rewrite('producer','use crate::pixel::{PixelConfig, PixelInit};','use crate::pixel::UniformWrite;')
    rewrite('producer','pub pixel: Option<(PixelInit, PixelConfig)>,',
        'pub pixel: Option<(k::RcPixelDeclaration, Option<UniformWrite>)>,')
    rewrite('pixel','pub(crate) type PixelInit = fn(usize, PixelConfig, &mut Option<Box<dyn PixelHook>>);','')
    rewrite('renderer','''if let Some((init, cfg)) = registered.pixel {
            init(registered.header.owner as usize, cfg, &mut self.pixel);''',
        '''if let Some((row, writer)) = registered.pixel {
            let cfg=crate::pixel::PixelConfig {
                allow_integer_scale:row.integer_scale!=0,allow_snapping:row.snapping!=0,
                uniform:writer.map(|write|(row.binding,row.bytes as usize,write)),
            };
            crate::pixel::install_pixel(registered.header.owner as usize, cfg, &mut self.pixel);''')
    reg='producer/registrar'
    rewrite(reg,'use crate::pixel::{install_pixel, PixelConfig, UniformWrite};','use crate::pixel::UniformWrite;')
    rewrite(reg,'use crate::gpu::{Gpu, Image};','use crate::gpu::Image;')
    p=src/(reg+'.rs')
    s=p.read_text()
    start=s.index('        if virtual_size.contains(&0)')
    s=s[:start]+'''        let mut row=k::RcPixelDeclaration::default();
        let (binding,len)=uniform.map_or((0,0),|(binding,len,_)|(binding,len as u64));
        if !k::rc_producer_pixel(&mut row,virtual_size[0],virtual_size[1],
            allow_integer_scale,allow_snapping,binding,len).unwrap() {
            crate::refusal::pixel_virtual(virtual_size[0],virtual_size[1]);
        }
        self.registered.pixel=Some((row,uniform.map(|(_,_,f)|f)));'''+s[s.index('\n    }',start):]
    for mip,n in [('false','1'),('true','count')]:
        start=s.index('        self.registered.textures.push(Image {\n')
        s=s[:start]+f'''        let plan=k::rc_producer_upload(binding,size[0],size[1],{n},{mip}).unwrap();
        self.registered.textures.push(Image {{plan,rgba}});'''+s[s.index('\n    }',start):]
    start=s.index('            length: if MIPS {')
    p.write_text(s[:start]+'''            measure:k::rc_array_measure(size[0],size[1],levels,MIPS).unwrap(),'''+s[s.index('\n        });',start):])
    rewrite('producer','pub length: fn(&Array) -> usize,','pub measure: k::RcArrayMeasure,')
    rewrite('layers','(a.length)(a)','(if a.measure.end_level==0 { a.measure.pixels as usize * a.measure.stride as usize } else { a.mip(a.measure.end_level).1 })')
    p=src/'gpu.rs'
    s=p.read_text()
    s=s[:s.index('/// Registration selects the upload')]+'''pub(crate) struct Image {
    pub plan: crate::rc_native::RcProducerUpload,
    pub rgba: Vec<u8>,
}
'''+s[s.index('\nimpl Image {'):]
    s=s.replace('image.size','[image.plan.image.width,image.plan.image.height]').replace('image.binding','image.plan.image.binding')
    p.write_text(s.replace('if MIPS { image.levels } else { 1 }','image.plan.image.levels'))
    rewrite('gpu/pipelines','(image.make)(self, w, image)',
        'match image.plan.mips {0=>self.immutable::<false>(w,image),1=>self.immutable::<true>(w,image),_=>unreachable!()}')
    p=src/'gpu/pipelines.rs'
    p.write_text(p.read_text().replace('image.binding','image.plan.image.binding'))
    rewrite('buffers','registered.textures.iter().any(|t| t.binding == *b)',
        'registered.textures.iter().any(|t| t.plan.image.binding == *b)')
