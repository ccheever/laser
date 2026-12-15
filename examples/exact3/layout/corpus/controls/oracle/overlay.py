"""Install the K control operations before attaching the inline consumers."""
from pathlib import Path
import re
import runpy

def replace(s,name,body,indent=''):
    start=s.index('{',s.index('fn '+name+'('))
    return s[:start+1]+'\n'+indent+'    '+body+s[s.index('\n'+indent+'}',start):]

def install(src,original,integrated=True):
    path=src/'controls'
    def read(name): return (original/'controls'/(name+'.rs')).read_text()
    def put(name,s): (path/(name+'.rs')).write_text(s)
    put('lc_controls',runpy.run_path('controls/oracle/source.py')['bridge']())
    s=replace(read('mod'),'count','lc_controls::count(self)','    ')
    s=replace(s,'browser_html','lc_controls::html(self)','    ')
    put('mod',s+'\nmod lc_controls;\n')
    put('client',replace(read('client'),'frame','super::lc_controls::client(&serde_json::to_vec(value).unwrap())'))
    s=replace(read('read'),'union','super::lc_controls::union(u,r)')
    put('read',replace(s,'axis_extent','super::lc_controls::control_extent(reversed,size,[start_border,end_border],[overflow_start,overflow_end],content)'))
    s=replace(read('tests'),'write_frames','super::lc_controls::write(frames)')
    put('tests',replace(s,'digest','crate::lc_captures::digest(MEASURE,None,&control.root.browser_html())') if integrated else s)
    s=replace(read('families'),'size','super::lc_controls::control_size(units)')
    put('families',replace(s,'all','''let table:[fn()->Vec<Control>;13]=[block_scroll_padding,content_area,contents,flex_alignment,flex_relative_overflow,flex_shares,grid_distribution,grid_ratio,grid_static_position,overfull,reachable_bounds,relative_percent,zero_area];
    let mut order=[0;13];
    assert!(crate::lc::lc_controls_families_all(&mut order).unwrap());
    order.into_iter().flat_map(|id|table[id as usize]()).collect()'''))
    # Keep the Rust case templates intact. Replace the parameter sweeps only.
    s=read('effect_controls')
    start=s.index('                let child =')
    template=s[start:s.index('\n            }',start)]
    put('effect_controls',replace(s,'controls','''let mut controls=Vec::new();
    let mut row=[0;7];
    while crate::lc::lc_controls_effects(controls.len() as u32,&mut row).unwrap(){
        let [d,w,h,padding,e,x,y]=row;
        let display=[Display::Block,Display::Flex,Display::Grid][d as usize];
        let (w,h,padding)=(w as u16,h as u16,padding as u16);
        let effect=match e{0=>Effect::Filter,1=>Effect::BackdropFilter,2=>Effect::Rotate,3=>Effect::Scale,4=>Effect::Transform,5|6=>Effect::Translate([f32::from_bits(x as u32),f32::from_bits(y as u32)]),_=>unreachable!()};
'''+template+'''
    }
    controls'''))
    s=read('flex_keywords')
    def template(start):
        i=s.index(start,s.index('fn cases('))
        return s[i:s.index('\n',s.index('cases.push(Control',i))]
    put('flex_keywords',replace(s,'cases','''let mut cases=vec![];
    let mut row=[0;7];
    while crate::lc::lc_controls_flex_keywords(cases.len() as u32,&mut row).unwrap(){
        let [axis,d,k,w,t,factor,extra]=row;
        let dimension=[Dimension::Width,Dimension::Height,Dimension::Basis][d as usize];
        let keyword=[K::MinContent,K::MaxContent,K::FitContent][k as usize-1];
        let width=w as u16;
        if axis>=0 {
            let align=[AlignItems::Start,AlignItems::Stretch][extra as usize];
            let axis=[F::Row,F::Column][axis as usize];
            let content=["XX XXX","XXX X","XXXXXXX"][t as usize];
            let shrink=factor as u16;
            '''+template('let item = C::div()')+'''
        }else{
            let grow=factor as u16;
            let definite=extra!=0;
            '''+template('let mut item = C::div()')+'''
        }
    }
    cases'''))
