"""Forward only the helpers covered by the styles differential slice."""
import ast
import json
from pathlib import Path
import re
import shutil

here = Path(__file__).resolve().parent
group = here.parents[1]


def replace(text, signature, body):
    # The selected free functions end at column zero in the pinned sources.
    start = text.index(signature)
    opening = text.index('{',start)+1
    end = text.index('\n}',opening)
    return text[:opening]+'\n'+body+'\n'+text[end:]


def install_styles(lower, tag_data):
    shutil.copyfile(here/'decor_table.rs',lower/'lower_decor_k.rs')
    shutil.copyfile(here/'paint.rs',lower/'lower_paint_k.rs')
    shutil.copyfile(here/'class_cover.rs',lower/'lower_cover_k.rs')
    (lower/'lower_index_k.rs').write_text((here/'class_index.rs').read_text()+'\n'+(here/'class_store.rs').read_text())
    shutil.copyfile(here/'class_check.rs',lower/'lower_check_k.rs')
    shutil.copyfile(here/'class_merge.rs',lower/'lower_merge_k.rs')
    shutil.copyfile(here/'class_pairs.rs',lower/'lower_pairs_k.rs')
    shutil.copyfile(here/'class_select.rs',lower/'lower_select_k.rs')
    shutil.copyfile(here/'absolute.rs',lower/'lower_absolute_k.rs')
    shutil.copyfile(here/'class_projection.rs',lower/'lower_projection_k.rs')
    shutil.copyfile(here/'class_defaults.rs',lower/'lower_class_k.rs')
    (lower/'lower_style_k.rs').write_text((here/'helpers.rs').read_text()+'\n'+(here/'border.rs').read_text())
    (lower/'lower_computed_k.rs').write_text('use crate::lower_fold_graph::Roots;\n'+(here/'computed.rs').read_text())
    (lower/'lower_fold_graph.rs').write_text((here/'fold_graph.rs').read_text()+'\n'+(here/'fold_link.rs').read_text())
    shutil.copyfile(here/'choices.rs',lower/'lower_choice_k.rs')
    lib=lower/'lib.rs'
    old="pub decorations: BTreeMap<String, serde_json::Value>,"
    assert lib.read_text().count(old)==1
    lib.write_text(lib.read_text().replace(old,"pub decorations: lower_decor_k::Registry,"))
    old="pub(crate) atoms: BTreeMap<String, atoms::Declared>,"
    assert lib.read_text().count(old)==1
    lib.write_text(lib.read_text().replace(old,"pub(crate) atoms: atoms::AtomRegistry,"))
    old="pub styles: BTreeMap<String, Vec<Attr>>,\n    omitted_styles: BTreeMap<String, Vec<Attr>>,"
    assert lib.read_text().count(old)==1
    lib.write_text(lib.read_text().replace(old,"pub styles: lower_index_k::Classes,"))
    selection=lower/'selection.rs'
    old="styles: &BTreeMap<String, Vec<Attr>>"
    assert selection.read_text().count(old)==2
    selection.write_text(selection.read_text().replace(old,"styles: &crate::lower_index_k::Classes"))
    nodes=lower/'nodes.rs'
    text=nodes.read_text().replace('!self.omitted_styles.is_empty()', 'self.styles.has_omissions()')
    text=text.replace('self.omitted_styles.get(name)', 'self.styles.omitted(name)')
    assert 'omitted_styles' not in text
    nodes.write_text(text)
    for source in [lib,lower/'asserts.rs']:
        # The expressions adapter also constructs a temporary lowerer.
        # Its two default maps collapse into the same empty K registry.
        text=source.read_text()
        for init in ('BTreeMap::new()', 'Default::default()'):
            pair=f'        styles: {init},\n        omitted_styles: {init},'
            text=text.replace(pair,'        styles: Default::default(),')
        assert 'omitted_styles' not in text
        source.write_text(text)
        source.write_text(source.read_text().replace("decorations: BTreeMap::new(),", "decorations: Default::default(),").replace("atoms: BTreeMap::new(),","atoms: Default::default(),"))
    with (lower/'lib.rs').open('a') as file:
        file.write('\nmod lower_choice_k;\n')
        file.write('\nmod lower_computed_k;\n')
        file.write('\nmod lower_fold_graph;\n')
        file.write('\nmod lower_decor_k;\n')
        file.write('\nmod lower_paint_k;\n')
        file.write('\nmod lower_cover_k;\n')
        file.write('\nmod lower_index_k;\n')
        file.write('\nmod lower_check_k;\n')
        file.write('\nmod lower_merge_k;\n')
        file.write('\nmod lower_pairs_k;\n')
        file.write('\nmod lower_select_k;\n')
        file.write('\nmod lower_absolute_k;\n')
        file.write('\nmod lower_projection_k;\n')
        file.write('\nmod lower_class_k;\n')
        file.write('\nmod lower_style_k;\n')
    for module in ('atoms','decorations','class','atoms/style','shorthands','states','keyframes','type_tokens'):
        path = lower/(module+'.rs')
        text = path.read_text()
        if module in ('atoms','decorations'):
            flag = 'true' if module=='atoms' else 'false'
            text = replace(text,'fn check_field(',f'    crate::lower_style_k::field(tag, attrs, {flag})')
        if module=='decorations':
            start=text.index('                if !PAINT.contains')
            end=text.index('                    let component = Attr',start)
            text=text[:start]+"""                {
                    let (id,value,ty)=crate::lower_paint_k::expand(&declaration.name,attr)?;
"""+text[end:]
            text=text.replace('use serde_json::{json, Map, Value};','').replace('use exact_kernel_style::PropId;','')
            start=text.index('                    let literal = match value')
            end=text.index('\n                }',start)
            text=text[:start]+"""                    crate::lower_decor_k::pack(&mut rows,id,&value);""" +text[end:]
            start=text.index('            if self\n                .decorations')
            end=text.index('\n        }\n        Ok(())',start)
            text=text[:start]+"""            let phase=self.decorations.insert(&declaration.name, &rows);
            crate::lower_paint_k::publish(&declaration.name,phase,declaration.span)?;"""+text[end:]
            start=text.index('    pub(super) fn bind_decorations(')
            text=text[:start]+(here/'decor_bind.rs').read_text()+"}\n"
        if module=='atoms':
            start=text.index('/// A URL scheme with its colon')
            end=text.index('    /// `atoms=',start)
            text=text[:start]+"impl Lowerer<'_> {\n"+(here/'atom_form.rs').read_text()+"\n"+text[end:]
            start=text.index('    pub(super) fn bind_atom_faces(')
            text=text[:start]+(here/'atom_faces.rs').read_text()+"}\n"
            start=text.index('        let (values::PropSyntax::Atoms,')
            end=text.index('    /// `atomFaces=',start)
            text=text[:start]+(here/'atom_names.rs').read_text()+(here/'atom_publish.rs').read_text()+text[end:]
            text+=(here/'atom_registry.rs').read_text()+(here/'atom_scopes.rs').read_text()+(here/'atom_paint.rs').read_text()
            start=text.index('/// A declared kind:')
            end=text.index('/// Refuse `atoms`',start)
            text=text[:start]+text[end:]
            text=text.replace('use serde_json::{json, Map, Value};','')
        if module=='class':
            start=text.index('            for a in &s.attrs {',text.index('fn declare_styles('))
            end=text.index('            let capture = self',start)
            text=text[:start]+'''            for a in &s.attrs {
                if let Err(e)=crate::lower_check_k::validate(&s.name,a) {
                    self.errors.push(e);
                }
            }
''' + text[end:]
            start=text.index('        for s in &file.styles {',text.index('fn declare_styles('))
            end=text.index('            for a in &s.attrs',start)
            text=text[:start]+'''        let (_,decls)=crate::lower_index_k::encode(std::iter::empty(),&file.styles);
        let mut cursor=[0;4];
        while let Some((id,duplicate))=crate::lower_index_k::index(&self.styles,&decls,&mut cursor) {
            let s=&file.styles[id];
''' + text[end:]
            start=text.index('            if omitted.is_empty()',start)
            end=text.index('\n        }\n    }',start)
            text=text[:start]+'''            let (action,error)=crate::lower_index_k::publish(s,duplicate,omitted.len());
            self.styles.store(&s.name,action,kept,omitted);
            if let Some(e)=error { self.errors.push(e); }''' + text[end:]
            start=text.index('    let Some(c) = attrs.iter().find(', text.index('fn rows_mapped'))
            sides=text.index('            // Resolve the side defaults',start)
            finish=text.index('            Ok(Some((format!',sides)
            end=text.index('\n}',finish)
            text=text[:start]+'''    let keys=crate::lower_select_k::names(attrs);
    let Some(index)=crate::lower_select_k::find(&keys,"class") else { return Ok(None) };
    let c=&attrs[index];
    let (label,sa,sb)=crate::lower_select_k::select(c,style)?;
    let Some(sb)=sb else {
        let mut picks=vec![0;sa.len()];
        let n=cl_ffi::cl_styles_class_single(&keys,&crate::lower_select_k::names(sa),&mut picks).unwrap();
        crate::tags::record("class_single");
        return Ok(Some((label,picks[..n as usize].iter().map(|&i|sa[i as usize].clone()).collect())));
    };
    let Expr::Ternary(cond,yes,no,span)=&c.value else { unreachable!() };
    let (Expr::Ident(a,_),Expr::Ident(b,_))=(&**yes,&**no) else { unreachable!() };
''' + text[sides:finish] + '    Ok(Some((label, rows)))' + text[end:]
            start=text.index('            for s in sa.iter().chain(&sb)',sides)
            end=text.index('                // @ref',start)
            text=text[:start]+'''            let sources: Vec<_> = sa.iter().chain(&sb).collect();
            let picks=crate::lower_pairs_k::pairs(&keys,&sa,&sb,grouped);
            for item in picks.chunks_exact(5) {
                let s=sources[item[0] as usize];
                let side=|id:u32| if id==u32::MAX {
                    absent(s, unwritten, *span).unwrap_or(Expr::None(*span))
                } else {
                    sources[id as usize].value.clone()
                };
                let (va,vb)=(side(item[1]),side(item[2]));
''' + text[end:]
            start=text.index('                    let choice = |side:',start)
            end=text.index('                    choices.insert(',start)
            text=text[:start]+'''                    let choice=|id:u32,value:&Expr| if id==u32::MAX {
                        crate::selection::Choice::unwritten(s.span)
                    } else {
                        crate::selection::Choice::row(value,sources[id as usize].span)
                    };
''' + text[end:]
            text=text.replace('choice(&sa, &va)','choice(item[3], &va)').replace('choice(&sb, &vb)','choice(item[4], &vb)')
            start=text.index('                // @ref',text.index('for item in picks.chunks_exact(5)'))
            end=text.index('                if let Some(choices)',start)
            text=text[:start]+'''                let (literal,written)=crate::lower_merge_k::merge(s,a,b,&va,&vb)?;
''' + text[end:]
            start=text.index('                // The same literal',start)
            end=text.index('                rows.push(Attr',start)
            text=text[:start]+'''                let value=if literal {va} else {
                    Expr::Ternary(cond.clone(), Box::new(va), Box::new(vb), *span)
                };
''' + text[end:]
            text=text.replace('if !attrs.iter().any(|a| a.name == "class") {',
                'if crate::lower_select_k::find(&crate::lower_select_k::names(attrs),"class").is_none() {')
            text=text.replace('if !default_axes(attrs) || !default_axes(class) {',
                'if !crate::lower_cover_k::cover("scroll",attrs,class,&[]).unwrap() {')
            start=text.index('                Some((cx, tag)) if match tag {')
            end=text.index(' => Some((',start)
            text=text[:start]+'''                Some((cx,tag)) if crate::lower_cover_k::cover(tag,attrs,sa,sb)?''' + text[end:]
            start=text.index('fn may_hold_absolute(')
            opening=text.index('{',start)+1
            end=text.index('\n    }',opening)
            text=text[:opening]+'\n        crate::lower_absolute_k::absolute(self, nodes)'+text[end:]
            text = replace(text,'fn default_axes(','    crate::lower_style_k::axes(attrs)')
            text = replace(text,'fn longhands(', '    crate::lower_projection_k::longhands(a)')
            text = replace(text,'fn absent(','    crate::lower_class_k::absent(a, unwritten, span)')
            text = replace(text,'fn by_row(','''    let peers = crate::lower_class_k::pool(both);
    let mut output = Vec::new();
    for a in style {
        let rows = crate::lower_class_k::ids(a);
        let mixed = absent(a, unwritten, a.span).is_none();
        let split = cl_ffi::cl_styles_class_split(a.name.as_bytes(), &rows, &peers, mixed).unwrap();
        crate::tags::record("class_split");
        match split {
            0 => output.push(a.clone()),
            1 => output.extend(longhands(a).unwrap_or_else(|| vec![a.clone()])),
            _ => panic!("invalid class row projection"),
        }
    }
    output''')
        if module=='shorthands':
            text=replace(text,'fn words(', '    crate::lower_style_k::words(text, false)')
            text = shorthand_bridge(text,tag_data)
        if module=='states':
            text = state_bridge(text)
        if module=='atoms/style':
            text=(here/'atom_finish.rs').read_text()+"impl Lowerer<'_> {\n"+(here/'atom_style.rs').read_text()+"}\n"
        if module=='type_tokens':
            text = type_bridge(text)
        if module=='keyframes':
            text = frame_bridge(text)
        path.write_text(text)


def shorthand_bridge(text, tag_data):
    # Static Rust storage for the slices returned by rows. K chooses the
    # ordered wire IDs on each call. No lookup by input key is done here.
    start=text.index('pub(crate) fn component(')
    end=text.index('/// `scroll-timeline:',start)
    text=text[:start]+(here/'component.rs').read_text()+'\n'+text[end:]
    start=text.index('const FONT_LONGHANDS:')
    end=text.index('/// `text-box` (',start)
    text=text[:start]+text[end:]
    start=text.index("impl Lowerer<'_> {")
    end=text.index('/// Native interaction limits',start)
    text=text[:start]+(here/'shorthand_bind.rs').read_text()+'\n'+text[end:]
    start=text.index('pub fn style_values(')
    end=text.index('/// A computed value that builds',start)
    text=text[:start]+(here/'style_values.rs').read_text()+'\n'+text[end:]
    text=replace(text,'fn template_words(', '    crate::lower_style_k::template_words(parts, span)')
    text=replace(text,'fn sides(', '    crate::lower_style_k::sides(name, value)')
    text=replace(text,"fn computed_list<'e>(", "    crate::lower_style_k::computed_list(name, value, body)")
    text=text.replace('use exact_kernel_style::style::sides as box_sides;', '')
    text=replace(text,'fn literals(', '    crate::lower_style_k::literals(e)')
    text=replace(text,'fn portable_literal(', '    crate::lower_style_k::portable_literal(value, name)')
    text=replace(text,'fn text_box(', '    crate::lower_style_k::text_box(name, text, span)')
    text=replace(text,'fn vertical_align(', '    crate::lower_style_k::vertical_align(text, span)')
    text=replace(text,'fn timeline(', '    crate::lower_style_k::timeline(name, text, span)')
    text=replace(text,'fn check_text_box(', '    crate::lower_style_k::check_text_box(tag, parent_tag, attrs)')
    text=replace(text,'fn columns(', '    crate::lower_style_k::columns(text, span)')
    text=replace(text,'fn columns_longhand(', '    crate::lower_style_k::columns_longhand(name, text, span)')
    start=text.index('fn border(')
    text=text[:start]+text[text.index('\n}',start)+2:]
    text=replace(text,'fn decoration(', '    crate::lower_style_k::decoration(text, span)')
    text=replace(text,'fn font(', '    crate::lower_style_k::font(text, span)')
    text=replace(text,'fn font_clear(', '    crate::lower_style_k::font_clear(text)')
    # Rust borrows this constant outside the shorthand module too.
    # Convert the same K row bytes used by cl_values_four_sided.
    source=(group.parent/'values/style_syntax.lsrk').read_text()
    pairs=ast.literal_eval(re.search(r'^const CL_VALUES_PAIRS: Slice\[u8\]=(.+)$',source,re.M)[1])
    assert len(pairs)==14
    items=[f'[StyleId::ALL[{a}],StyleId::ALL[{b}]]' for a,b in zip(pairs[::2],pairs[1::2])]
    begin=text.index('pub(crate) const PAIRS:')
    end=text.index('\n];',begin)+3
    text=text[:begin]+'pub(crate) const PAIRS: [[StyleId; 2]; 7] = ['+','.join(items)+'];'+text[end:]
    choices=[]
    while tag_data:
        family,k=tag_data[:2]
        size=int.from_bytes(tag_data[2:4],'little')
        payload=tag_data[4+k:4+k+size]
        if family==6:
            ids=','.join(f'StyleId::ALL[{n}]' for n in payload)
            choices.append(f'(&{list(payload)},&[{ids}])')
        tag_data=tag_data[4+k+size:]
    assert len(choices)==17
    text=replace(text,'fn rows(','''
    const STORAGE: &[(&[u8], &[StyleId])] = &[FIELDS];
    let mut bytes=[0;256];
    let n=cl_ffi::cl_styles_rows(name.as_bytes(),&mut bytes).unwrap();
    crate::tags::record("shorthand_rows");
    STORAGE.iter().find(|(key,_)|*key==&bytes[..n as usize]).unwrap().1'''.replace('FIELDS',','.join(choices)))
    text=replace(text,'fn text_box_trim_refusal(','''
    let mut dst=vec![0;256+name.len()+tag.len()];
    let n=cl_ffi::cl_styles_text_box_trim_refusal(name.as_bytes(),tag.as_bytes(),module,&mut dst).unwrap();
    crate::tags::record("text_box_trim");
    (n!=0).then(||crate::lower_style_k::text(dst,n))''')
    text=replace(text,'fn is_symmetric_logical(','''
    cl_ffi::cl_styles_symmetric_logical(name.as_bytes()).unwrap()''')
    return replace(text,'fn longhands(','''
    let mut dst=vec![0;128+4*name.len()];
    let n=cl_ffi::cl_styles_longhands(name.as_bytes(),&mut dst).unwrap();
    crate::tags::record("longhands");
    crate::lower_style_k::text(dst,n).split('\\0').map(str::to_owned).collect()''')


def state_bridge(text):
    start=text.index('        let disabled_look = parts.iter()')
    end=text.index('\n    }\n}',start)
    text=text[:start]+(here/'state_place.rs').read_text()+text[end:]
    text=text.replace('use contract_syntax::state::state_of;', '')
    start=text.index("        // Each part's row,")
    end=text.index("        // The conditions,",start)
    text=text[:start]+(here/'state_route.rs').read_text()+text[end:]
    start=text.index('        // The conditions,')
    end=text.index('        // Each folded longhand',start)
    text=text[:start]+(here/'state_conditions.rs').read_text()+text[end:]
    start=text.index('        // Each folded longhand')
    tail=text.index('        let mut placement=',start)
    text=text[:start]+(here/'state_order.rs').read_text()+(here/'state_fold.rs').read_text()+text[tail:]
    start=text.index('fn over(')
    end=text.index('/// Whether `e` names a metric',start)
    text=text[:start]+text[end:]
    start=text.index('/// `value` as the cases')
    end=text.index('/// The CSS name of a row',start)
    text=text[:start]+(here/'state_choose.rs').read_text()+'\n'+text[end:]
    start=text.index('fn press_row(')
    end=text.index("impl Lowerer<'_>",start)
    text=text[:start]+(here/'state_press.rs').read_text()+'\n'+text[end:]
    start=text.index('fn longhands(')
    end=text.index('/// Whether `e` names a metric',start)
    text=text[:start]+(here/'state_parts.rs').read_text()+'\n'+text[end:]
    text=replace(text,'fn metric_in(', '    crate::lower_style_k::state_choices(e) & 1 != 0')
    text=replace(text,'fn unset_in(', '    crate::lower_style_k::state_choices(e) & 2 != 0')
    k=(group/'states.lsrk').read_text()
    literal=re.search(r'^const CL_PRESS_OPACITY_TO: [^=]+=(.*)$',k,re.M)[1]
    value=json.dumps(ast.literal_eval(literal).decode())
    text=re.sub(r'pub const PRESS_OPACITY_TO: &str = .*?;',f'pub const PRESS_OPACITY_TO: &str = {value};',text)
    text=text[:text.index('/// The rows a runner-known')] + text[text.index('/// Nodes whose platform'):]
    text=replace(text,'fn active_target(','''
    let id=cl_ffi::cl_styles_active_target(row.as_bytes()).unwrap();
    crate::tags::record("active_target");
    if id==u32::MAX { return None; }
    let i=id as usize;
    Some(tags::AttrTarget::Styles(&exact_kernel_style::StyleId::ALL[i..i+1]))''')
    text=text[:text.index('/// Whether a row `name`')] + text[text.index('/// The host applies these state rows'):]
    text=replace(text,'fn literal_rows(','''
    cl_ffi::cl_styles_literal_rows(state.as_bytes()).unwrap()''')
    text=replace(text,'fn refusal(','''
    crate::lower_style_k::refusal(state,row,values)''')
    text=replace(text,'fn checked_as(','''
    let mut dst=vec![0;8+row.len()];
    let n=cl_ffi::cl_styles_checked_as(state.as_bytes(),row.as_bytes(),&mut dst).unwrap();
    crate::tags::record("state_checked_as");
    crate::lower_style_k::text(dst,n)''')
    # The pinned row_name signature returns a static reference. Give
    # the K result static storage without repeating the spellings here.
    return replace(text,'fn row_name(','''
    use std::sync::OnceLock;
    static NAMES: [OnceLock<[u8;64]>; exact_kernel_style::StyleId::ALL.len()] =
        [const { OnceLock::new() }; exact_kernel_style::StyleId::ALL.len()];
    let mut dst=[0;64];
    let n=cl_ffi::cl_styles_row_name(id as u32,&mut dst).unwrap() as usize;
    crate::tags::record("state_row_name");
    if n==0 { return None; }
    let bytes=NAMES[id as usize].get_or_init(||dst);
    assert_eq!(bytes,&dst);
    Some(std::str::from_utf8(&bytes[..n]).unwrap())''')


def type_bridge(text):
    text=text.replace('use exact_kernel_style::style::theme::typeface;', '')
    start=text.index('    pub(super) fn theme_stacks(')
    end=text.index("\n}\n",start)
    text=text[:start]+(here/'stacks.rs').read_text()+(here/'type_bindings.rs').read_text()+text[end:]
    text+='\n'+(here/'stack_input.rs').read_text()
    text=text[:text.index('/// The rows a type value')] + text[text.index('impl Lowerer'):]
    text=text[:text.index("/// A type token's written")] + text[text.index('/// The tokens of'):]
    text+='\n'+(here/'faces.rs').read_text()+(here/'named.rs').read_text()
    return replace(text,'fn tokens_named(','''
    let (leaves,spans) = named_stream(cx,a);
    let data=face_data(font,declared);
    let mut dst=vec![0; a.name.len()+2*leaves.len()+data.len()+384];
    let status=cl_ffi::cl_styles_tokens_named(a.name.as_bytes(),&leaves,&data,kind as u32,element_children,&mut dst).unwrap();
    crate::tags::record("tokens_named");
    let choice=(status>>32) as u32;
    if choice==0 { return Ok(None); }
    let bytes=&dst[..status as u32 as usize];
    if choice==1 {
        return Ok(Some(bytes.iter().map(|&id|StyleId::ALL[id as usize]).collect()));
    }
    let span=if choice==2 { a.value.span() } else { spans[(choice-3) as usize] };
    let (id,message)=std::str::from_utf8(bytes).unwrap().split_once(char::from(0)).unwrap();
    let id=match id {
        "lower-font-face"=>"lower-font-face",
        "forma-kind"=>"forma-kind",
        "forma-type-longhands"=>"forma-type-longhands",
        "forma-inherited-axis"=>"forma-inherited-axis",
        _=>panic!("invalid token diagnostic"),
    };
    err(id,message,span)''')


def frame_bridge(text):
    limit=text[text.index('#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub(crate) enum Limit'):text.index('impl Limit {')]
    limit+='impl Limit {\n    pub(crate) fn diagnostic(self, span: contract_syntax::Span) -> String { display_limit(self, span) }\n}\n'
    tokens=text[text.index('/// A colour keyframe'):]
    text=(here/'fold.rs').read_text()+'\n'+limit+(here/'budget.rs').read_text()+'\n'+tokens
    return replace(text,'fn tokens(','''
    use contract_syntax::{Expr,Span};
    let mut stream=crate::tags::attrs::Stream::new();
    for entry in theme {
        stream.push(&entry.name,&Expr::Str(entry.value.clone(),Span::default()));
        stream.push(entry.role.as_deref().unwrap_or(""),&Expr::Bool(!entry.slices.is_empty(),Span::default()));
    }
    let mut dst=vec![0;value.len()+128];
    loop {
        let status=cl_ffi::cl_styles_tokens(value.as_bytes(),&stream.data,&mut dst).unwrap();
        if status==u64::MAX {
            let next=dst.len().checked_mul(2).unwrap();
            assert!(u32::try_from(next).is_ok());
            dst.resize(next,0);
            continue;
        }
        crate::tags::record("keyframe_tokens");
        let out=crate::lower_style_k::text(dst,status as u32);
        return match status>>32 {
            0 => Ok(out),
            1 => Err(out),
            _ => unreachable!(),
        };
    }''')


def state_probe(rust):
    """Build the private comparison only after the stock suites finish."""
    reference = (rust/'states.rs').read_text()
    cases = (here.parent/'state_choose_cases.rs').read_text()
    def section(text, start, end):
        a = text.index(start)
        return text[a:text.index(end, a)]
    # Keep the reference independent of the installed state projection.
    return ''.join([
        '\n#[cfg(test)]\nmod state_oracle {\nuse super::*;\nuse contract_syntax::BinOp;\n',
        section(reference, 'fn over(', '/// Whether `e` names a metric'),
        section(reference, 'fn unset_in(', '/// The CSS name of a row'),
        section(cases, 'fn tree(', 'fn sample('),
        cases[cases.index('pub fn run()'):],
        (here/'state_probe.inc').read_text(),
        '\n}\n',
    ])
