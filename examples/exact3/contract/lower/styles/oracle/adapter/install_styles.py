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
    shutil.copyfile(here/'helpers.rs',lower/'lower_style_k.rs')
    with (lower/'lib.rs').open('a') as file:
        file.write('\nmod lower_style_k;\n')
    for module in ('atoms','decorations','class','atoms/style','shorthands','states'):
        path = lower/(module+'.rs')
        text = path.read_text()
        if module in ('atoms','decorations'):
            flag = 'true' if module=='atoms' else 'false'
            text = replace(text,'fn check_field(',f'    crate::lower_style_k::field(tag, attrs, {flag})')
        if module=='atoms':
            text = replace(text,'fn scheme(','''    crate::tags::record("atom_scheme");
    cl_ffi::cl_styles_scheme(text.as_bytes()).unwrap()''')
        if module=='class':
            text = replace(text,'fn default_axes(','    crate::lower_style_k::axes(attrs)')
        if module in ('atoms/style','shorthands'):
            flag = 'true' if module=='atoms/style' else 'false'
            text = replace(text,'fn words(',f'    crate::lower_style_k::words(text, {flag})')
        if module=='shorthands':
            text = shorthand_bridge(text,tag_data)
        if module=='states':
            text = state_bridge(text)
        path.write_text(text)


def shorthand_bridge(text, tag_data):
    # Static Rust storage for the slices returned by rows. K chooses the
    # ordered wire IDs on each call. No lookup by input key is done here.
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
    return replace(text,'fn row_name(','''
    let mut dst=[0;64];
    let n=cl_ffi::cl_styles_row_name(id as u32,&mut dst).unwrap();
    if n==0 { return None; }
    let name=std::str::from_utf8(&dst[..n as usize]).unwrap();
    Some(["color","background-color","opacity","box-shadow","-exact-tint-color","scale",
          "border-top-color","border-right-color","border-bottom-color","border-left-color"]
          .into_iter().find(|&s|s==name).unwrap())''')
