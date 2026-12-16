"""Build in an isolated workspace. Leave every test path and Cargo lock intact."""
from pathlib import Path
import os, re, shutil

def body(text,name,replacement):
    start=text.index('fn '+name+'(')
    end=text.index('\n}',start)
    return text[:text.index('{',start)+1]+'\n    '+replacement+text[end:]

def prepare(root,rust,work):
    dest=work/'workspace'
    if not dest.exists():
        shutil.copytree(rust,dest,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
    src=dest/'engine/core-link/src'
    base=rust/'engine/core-link/src'
    adapter=root/'oracle/adapter'
    lib=(base/'lib.rs').read_text()
    lib=body(lib,'boot_at_with_facts',(adapter/'boot.rs').read_text())
    start=lib.index('fn driver(')
    end=lib.index('\n}',start)+2
    lib=lib[:start]+(adapter/'driver.rs').read_text()+lib[end:]
    from .product import product
    lib=product(lib)
    for i,name in enumerate(['emit','emit_images','emit_tier2','emit_images_tier2','emit_terminal','emit_terminal_module']):
        lib=body(lib,name,f'selected_emit(p,{i})')
    lib+='\n'+(adapter/'terminal.rs').read_text()
    lib=body(lib,'emit_collection',"""
    let mut dst=[0;160];
    let n=bridge::ffi::cl_emit_collection(&bridge::product::collection(plan),&mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()""")
    (src/'lib.rs').write_text(lib+'\nmod bridge;\n')
    (src/'development.rs').write_text((adapter/'development.rs').read_text()+(work/'catalogue.txt').read_text())
    (src/'bridge.rs').write_text('pub(crate) use cl_abi::ffi;\n'+(root/'oracle/projection.rs').read_text()+(adapter/'caps.rs').read_text())
    shutil.copyfile(adapter/'tier2.rs',src/'tier2.rs')
    with (src/'bridge.rs').open('a') as f:
        f.write('mod columns { extern crate alloc;\n'+(root/'vendor/engine/core-plan/bytecode/oracle/adapter/tables.rs').read_text()+'}\n')
    pred=(base/'predicates.rs').read_text()
    a=pred.index('    for node in p.nodes.iter() {',pred.index('// Evaluate each border side'))
    pred=pred[:a]+(adapter/'border.rs').read_text()+pred[pred.index('\n}',a):]
    pred=body(pred,'plan_uses_material','crate::bridge::surface(p)&1!=0')
    pred=body(pred,'plan_uses_scroll_edge','crate::bridge::surface(p)&2!=0')
    pred=body(pred,'plan_uses_android_transforms',"""
    let angles=plan.bindings.iter().filter_map(|b|exact_core_plan::presentation::planar_rotation(plan,&b)).map(f32::to_bits).collect::<Vec<_>>();
    crate::bridge::ffi::cl_android_transforms(plan_uses_standalone_translate(plan),&angles).unwrap()""")
    pred=body(pred,'plan_uses_dialogs','crate::bridge::command(p,256)')
    pred=body(pred,'plan_uses_hrefs','crate::bridge::command(p,512)')
    for suffix,fields in [('images','kinds'),('vectors','kinds'),('native_views','kinds'),
                          ('paragraphs','kinds parents'),('color_scheme','styles'),('accent_color','styles')]:
        name='plan_uses_'+suffix
        args=', '.join('&crate::bridge::'+f+'(p)' for f in fields.split())
        pred=body(pred,name,'crate::bridge::ffi::cl_'+name+'('+args+').unwrap()')
    tagged='let q=crate::bridge::Query::tier2(p,&Default::default()); crate::bridge::ffi::cl_plan_uses_{}(&q.a,&q.text).unwrap()'
    pred=body(pred,'plan_uses_video',tagged.format('video'))
    for bit,suffix in enumerate(['element_scroll','field_commands','window_commands','host_commands','set_scheme','open_window']):
        pred=body(pred,'plan_uses_'+suffix,f'crate::bridge::command(p,{1<<bit})')
    pred=pred[:pred.index('fn window_command')]+pred[pred.index('/// Only a bare focus'):]
    pred=body(pred,'plan_uses_native_tab_bar','crate::bridge::nodes(p)&1!=0')
    pred=body(pred,'plan_uses_standalone_translate','crate::bridge::nodes(p)&2!=0')
    pred=body(pred,'refresh_sites','crate::bridge::refresh(p).into_iter()')
    pred=pred[:pred.index('fn dataset_has_unconditional_gesture')]+pred[pred.index('/// Whether `p` declares any non-'): ]
    (src/'predicates.rs').write_text(pred)
    paint=(base/'paint_values.rs').read_text()
    paint=body(paint,'convert_easing',(adapter/'easing.rs').read_text())
    paint=body(paint,'foreground_blur_radius',"""
    let first=match filters.0.first(){Some(FilterFn::Blur(n))=>Some(n.to_bits()),_=>None};
    let result=crate::bridge::ffi::cl_blur(crate::bridge::size(filters.0.len()),first.is_some(),first.unwrap_or(0)).unwrap();
    u32::try_from(result).ok().map(f32::from_bits)""")
    for bit,suffix in enumerate(['box_shadow','gradient','translate','animations']):
        paint=body(paint,'plan_uses_'+suffix,f'crate::bridge::paints(p).0 & {1<<bit} != 0')
    paint=body(paint,'press_feedback_bindings','crate::bridge::presses(p).into_iter()')
    paint=paint.replace('press_opacity_active, press_scale_active, ','')
    paint=body(paint,'animation_bindings','crate::bridge::paints(p).1.into_iter()')
    paint=paint[:paint.index('fn uses_layers')]+paint[paint.index('/// Whether `p` declares any `translate`'):]
    (src/'paint_values.rs').write_text(paint)
    native=body((base/'native.rs').read_text(),'clipboard_writer','crate::bridge::clipboard(plan,manifest)')
    native=body(native,'clipboard_admission_link','crate::bridge::clipboard_link(plan)')
    native=body(native,'body_links','crate::bridge::bodies(p,session,development)')
    native=native[:native.index('/// Read the app')]+(adapter/'native.rs').read_text()
    for name in ['uikit','appkit']:
        i=native.index('fn '+name+'(')
        native=native[:i]+native[native.index('\n}',i)+2:]
    for i,name in enumerate(['emit_native','emit_native_with_colours','emit_uikit','emit_uikit_development','emit_appkit','emit_appkit_development']):
        literal='literal_colours' if i==1 else 'false'
        native=body(native,name,f'target(p,{i},with_images,tier2,native,scene_admission,{literal})')
    native=body(native,'emit_module_development','target(p,6,images,tier2,false,false,false)')
    (src/'native.rs').write_text(native)
    fonts=(base/'fonts.rs').read_text()
    counts='p.faces.len() as u32,p.families.len() as u32,p.stacks.len() as u32'
    for suffix,more in [('custom_fonts',''),('font_typography',',&crate::bridge::styles(p)'),
                        ('android_typography',',&crate::bridge::styles(p),&crate::bridge::kinds(p),&crate::bridge::parents(p)')]:
        name='plan_uses_'+suffix
        fonts=body(fonts,name,'crate::bridge::ffi::cl_'+name+'('+counts+more+').unwrap()')
    fonts=body(fonts,'plan_uses_select',tagged.format('select'))
    fonts=body(fonts,'serialize_custom_font_stacks','''
    let q=crate::bridge::font_rows(plan);
    let mut buf=vec![0;128];
    loop {
        let n=crate::bridge::ffi::cl_serialize_custom_font_stacks(&q.a,&q.text,&mut buf).unwrap();
        match n {
            0=>return None,
            u32::MAX=>buf.resize(crate::bridge::larger(buf.len()),0),
            _=>{buf.truncate(n as usize);return Some(buf)}
        }
    }''')
    (src/'fonts.rs').write_text(fonts.replace('use std::fmt::Write;',''))
    (src/'bridge.rs').open('a').write((adapter/'values.rs').read_text())
    box=(adapter/'box.rs').read_text()
    for name in ('box_rows','dimension_rows'):
        box+='\nmod '+name+' {\n'+(root/'oracle'/(name+'.rs')).read_text()+'}\n'
    (src/'box_values.rs').write_text(box)
    style=body((base/'style.rs').read_text(),'pack_grid_placement',"""
    let p=exact_kernel_style::style::grid::GridPlacement::parse(text)?;
    let (s,a)=crate::bridge::line(&p.start);
    let (e,b)=crate::bridge::line(&p.end);
    let r=crate::bridge::ffi::cl_grid_placement(s,a,e,b).unwrap();
    (r!=u64::MAX).then_some([r as u32,(r>>32) as u32])""")
    style=body(style,'open_padding',(adapter/'padding.rs').read_text())
    style=body(style,'returns','crate::bridge::ffi::cl_returns(code,crate::bridge::size(at)).unwrap()')
    (src/'style.rs').write_text(style.replace('fn returns(code: &[u8], mut at:', 'fn returns(code: &[u8], at:'))
    grid=body((base/'grid.rs').read_text(),'tracks',"""
    let parsed=exact_kernel_style::style::GridTracks::parse(text)?;
    crate::bridge::tracks(parsed.css())""")
    grid=grid[:grid.index('fn lower(')]+grid[grid.index('pub const LINK:'):]
    grid=grid[:grid.index('fn configure_with(')]+(adapter/'configure.rs').read_text()
    (src/'grid.rs').write_text(grid.replace('{LayoutDriver, GRID_TRACK_LIMIT}','LayoutDriver').replace('{install, Breadth, Track}','{install, Track}'))
    with (src/'bridge.rs').open('a') as f:
        f.write('pub(crate) mod product {\n'+(root/'oracle/product.rs').read_text()+(adapter/'fetch.rs').read_text()+'}\n')
        f.write((root/'oracle/math_words.rs').read_text()+(adapter/'math.rs').read_text())
    math=(base/'math.rs').read_text()
    for name,arg in [('reads_env','ops'),('format_op','op')]:
        math=body(math,name,f'crate::bridge::{name}({arg})')
    shared=root/'vendor/engine/core-layout/oracle/adapter'
    with (src/'bridge.rs').open('a') as f:
        f.write('pub use font_math::eval_font_ops; mod font_math { use super::MathOp; use ::cl_abi::ffi as cl_abi; use exact_core::layout_seam::FontCalculation;\n')
        f.write((shared/'font.rs').read_text()+(shared/'eval.rs').read_text()+'}\n')
    math=math.replace('exact_core_layout::math::eval_font_ops(', 'crate::bridge::eval_font_ops(')
    start=math.index('        if usize::from(fixed)')
    math=math[:start]+'        crate::bridge::combine(self as u32,ops,fixed)'+math[math.index('\n    }',start):]
    math=math[:math.index('static TABLE:')]+math[math.index('pub(crate) fn resolve_font('):]
    for name in ('lower_viewport_unit','lower_dimension'):
        i=math.index('fn '+name+'(')
        a=math.rfind('\n',0,i)+1
        math=math[:a]+math[math.index('\n}',i)+2:]
    math+='\n'+(root/'oracle/dimension_rows.rs').read_text()+(adapter/'dimensions.rs').read_text()
    (src/'math.rs').write_text(math)
    shutil.copyfile(adapter/'cli.rs',src/'bin/exact-core-link.rs')
    return dest

def integrate(root,rust,work,run,evidence):
    dest=prepare(root,rust,work)
    abi=work/'abi'
    from peers import build
    peer=build(root,work,run,3,False)
    (abi/'integrated.rs').write_text((abi/'cl.rs').read_text()+peer)
    run(3,'rustc','--edition=2021','--crate-type=rlib','--crate-name=cl_abi','-O','abi/integrated.rs',
        '-Lnative=abi','-lstatic=cl','-lstatic=peer','-o','abi/libcl_abi.rlib')
    os.environ.update(CL_ABI=str(abi),RUSTC_WORKSPACE_WRAPPER=str(root/'oracle/adapter/compiler.py'))
    run(3,'cargo','test','--offline','--locked','-p','exact-core-link','--no-run',
        cwd=dest,fixture_probe=True,scope='full mixed workspace')
    def suite(pkg,args):
        log=run(3,'cargo','test','--offline','--locked','--no-fail-fast','-p',pkg,
                *args,cwd=dest,scope='mixed adapter, no whole-crate bypass')
        counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
        assert counts
        evidence['rungs']['3'][-1].update(zip(('passed','failed','ignored'),map(sum,zip(*[map(int,c) for c in counts]))))
    suite('exact-core-link',['--lib','--bins']+sum([['--test',t] for t in
            ['colour_roles_admission','column','components','link_map','product_native','tier2_selected']],[]))
    from cli import compare
    run(3,'cargo','build','--offline','--locked','-p','exact-core-link','--bin','exact-core-link',cwd=dest)
    count=compare(root,work,Path(os.environ['CARGO_TARGET_DIR'])/'debug/exact-core-link')
    evidence['rungs']['3'][-1].update(cli_comparisons=count)
    suite('exact-core-products',[])
