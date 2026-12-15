"""Clone the named call chain for each seed so each negative test sees one fault."""
import re

# Select one existing oracle result (or private transition check) per fault.
seeds = [
    ("row raster","not invert and (colour&255)==0","false","test_lx_short_rows"),
    ("picture","if (colour&255)!=0:","if true:","test_lx_short_rows"),
    ("wrap","lx_visible(joined)>limit:\n      if ink>widest:", "lx_visible(joined)>limit:\n      if true:","test_lx_widest"),
    ("bdf_scan","advance>255","advance>=255","test_lx_build_edges"),
    ("bdf_scan","not bitmap or rows!=18","not bitmap and rows!=18","test_lx_build_edges"),
    ("bdf_scan","rows!=18 or advance>255","rows!=18 and advance>255","test_lx_build_edges"),
    ("bdf_scan","c==0 or d==0","c==0 and d==0","test_lx_build_edges"),
    ("bdf_scan","if bits>65535","if bits>=65535","test_lx_build_edges"),
    ("build_step","if done==6:","if true:","test_lx_build_edges"),
    ("scaled test_ppm","while start<src.len:","while start<=src.len:","ppm 0 "),
    ("fits_edge","n<=2147483647","n<2147483647","test_lx_frame_extra"),
    ("intersect_fits rect","not lx_fits_edge(end) or not lx_fits_edge(other)","false","test_lx_frame_extra"),
    ("rect","not lx_intersect_fits(a: a.x,b: a.w,x: s[4],y: s[6])","false","test_lx_frame_extra"),
    ("contains_status","if lx_contains(l:,t:,w:,h:,x:,y:):","if true:","test_lx_frame_extra"),
    ("contains_status","if lx_contains(l:,t:,w:,h:,x:,y:):","if false:","test_lx_frame_extra"),
    ("picture","if lx_empty(w: r.w,h: r.h): return true","if lx_empty(w: r.w,h: r.h): return false","test_lx_frame_extra"),
    ("raster","not lx_inner(s:, edit dst: tmp.as_mut_slice())","false","test_lx_frame_extra"),
    ("measure","lines>maximum/LX_LINE/scale","false","test_lx_measure_limits"),
    ("measure","as_u32(result>>32)>maximum/scale","false","test_lx_measure_limits"),
    ("caret face","if not caret:", "if true:","test_lx_paint_boundaries"),
    ("paint_actions","if role:","if false:","test_lx_paint_boundaries"),
    ("paint_actions","if scrolls:","if true:","test_lx_paint_boundaries"),
    ("display","if not secure:","if false:","test_lx_paint_boundaries"),
    ("label_next","depth>stack.len","depth>=stack.len","test_lx_paint_boundaries"),
    ("face","if empty:","if true:","test_lx_paint_boundaries"),
    ("paragraph","else if heading:","else if true:","test_lx_paint_boundaries"),
    ("reveal","within+height>offset+port","true","test_lx_host_boundaries"),
    ("strike","if tag<4:", "if false:","test_lx_host_boundaries"),
    ("finish_pass","if step!=2:","if true:","test_lx_host_boundaries"),
    ("finish_pass","step==2 and not calls","step==2 or not calls","test_lx_host_boundaries"),
    ("focus_by","node>8589934591","node>=8589934591","test_lx_host_boundaries"),
    ("focus_by","source>3","source>=3","test_lx_host_boundaries"),
    ("show_focus","state[LX_RING]==0","state[LX_RING]!=0","test_lx_host_boundaries"),
    ("pixel test_guard","if i>=as_u64(pixels.len): return 8589934592","if i>=as_u64(pixels.len): return 0","guard 0 "),
    ("scaled_count test_guard","if k*k>0xffffffff:","if false:","guard 2 "),
    ("contains_status test_guard","if x<l: return 0","if false: return 0","guard 7 "),
    ("fade_checked test_guard","*as_u64(alpha)>","*as_u64(alpha)>=","guard 12 "),
    ("sources","j: ids[j])!=0","j: ids[j])==0","test_lx_pictures"),
    ("keep_picture","if cmp==0: return true","if cmp==0: return false","test_lx_pictures"),
    ("face","if empty:","if not empty:","test_lx_faces"),
    ("line_position","if not base_whitespace(c):","if true:","test_lx_faces"),
    ("mail_slot","cursor.len!=2 or","cursor.len!=2 and","test_lx_reply_bounds"),
    ("mail_slot","cursor[0]>cursor[1] or","cursor[0]>cursor[1] and","test_lx_reply_bounds"),
    ("mail_slot","cursor.len!=2 or cursor[0]>cursor[1] or cursor[1]>capacity","false","test_lx_reply_bounds"),
    ("reply","dst.len<bytes","dst.len<=bytes","test_lx_reply_bounds"),
    ("reply test_reply","bits=bits>>8","bits=bits>>7","reply 0 4609"),
    ("bdf_num","value>2147483647","value>=2147483647","test_lx_bdf_edges"),
    ("bdf_bits","x>=16","x>16","test_lx_bdf_edges"),
    ("bdf_bits","s.len==0 or s.len>8","s.len==0 and s.len>8","test_lx_bdf_edges"),
    ("bdf_bits","s.len>8 or x>=16","s.len>8 and x>=16","test_lx_bdf_edges"),
    ("bdf_bits","s.len==0 or s.len>8 or x>=16","false","test_lx_bdf_edges"),
    ("bdf_scan","if cursor<src.len: cursor+=1","if false: cursor+=1","test_lx_bdf_edges"),
    ("bdf_scan","as_u64(rows)>as_u64(table.len)","as_u64(rows)>=as_u64(table.len)","test_lx_bdf_edges"),
    ("bdf_scan","bits>65535","false","test_lx_bdf_edges"),
    ("bdf_scan","dx<0 or w+%dx>16","false","test_lx_bdf_edges"),
    ("bdf_scan","top>=0 and as_u32(top)<rows","true","test_lx_bdf_edges"),
    ("bdf_scan","top>=0 and as_u32(top)<rows","top>=0 or as_u32(top)<rows","test_lx_bdf_edges"),
    ("bdf_scan","slot>=count","slot>count","test_lx_bdf_edges"),
    ("bdf","dst.len<3515","false","test_lx_bdf_edges"),
    ("compile_font","table[record_at+3+row]","table[record_at+3]","test_lx_compile"),
    ("label_push","children[children.len-1-i]","children[i]","test_lx_walk"),
    ("walk","focused and pos==","focused and pos!=","test_lx_walk"),
    ("turn","done<=3: return 4","done<3: return 4","test_lx_turn"),
    ("raster","hole.w>0 and hole.h>0","hole.w>0 or hole.h>0","test_lx_collapsed"),
    ("raster","hole.w>0","hole.w>=0","test_lx_collapsed"),
    ("raster","colours[3],invert: false","colours[3],invert: true","test_lx_collapsed"),
    ("ppm","as_u64(w),hex: false","as_u64(w),hex: true","test_lx_decimal"),
    ("ppm","as_u64(h),hex: false","as_u64(h),hex: true","test_lx_decimal"),
    ("wrap test_wrap","if not preserve and lx_space(s[i]):","if false:","wrap x612020620a 0 0 "),
    ("wrap test_wrap","(breaks and b==10)","(breaks or b==10)","wrap x612020620a 0 2 "),
    ("wrap","if ink>widest:", "if true:","test_lx_widest"),
    ("wrap","\n  if ink>widest:", "\n  if true:","test_lx_widest"),
    ("wrap","\n  if ink>widest:", "\n  if false:","test_lx_widest"),
    ("measure","if offer==0:", "if true:","test_lx_widest"),
    ("measure","if work[i]==10:", "if work[i]!=10:","test_lx_widest"),
    ("mail_slot","if slot==cursor[1]", "if slot!=cursor[1]", "test_lx_mail"),
    ("notify","phase==3 and present", "phase==3 and not present", "test_lx_mail"),
    ("pointer","if event!=4:", "if false:", "test_lx_release"),
    ("aim","if takes:", "if false:", "test_lx_pointer_edges"),
    ("button_action", "enabled and not repeated", "enabled or not repeated", "test_lx_device"),
    ("stroke test_op", "if back or", "if back and", "test_lx_stroke"),
    ("edit test_edit", "name.len!=0", "name.len==0", "edit x x48 "),
    ("tab", "if prev!=0", "if prev==0", "test_lx_tab"),
    ("nearest", "s.far<=t.near", "s.far<t.near", "remote 1 4294967303 0 0 0 0 "),
    ("beats better nearest", "m<one", "m<=one", "remote 1 4294967297 0 0 2 2 1 2 2 2 1 "),
    ("beats better nearest", "m<b.far", "m<=b.far", "remote 1 4294967297 0 0 2 2 1 2 2 2 1 "),
    ("hit", "i>=9", "i>9", "hit 0 0 "),
    ("pointer", "if event==9:", "if event==10:", "test_lx_pointer_edges"),
    ("scaled test_ppm", "dst[pos]=src[start+x]", "dst[pos]=0", "ppm 0 "),
    ("line_end", "lines[i]==10", "lines[i]!=10", "test_lx_font_bounds"),
    ("run", "if first:", "if not first:", "test_lx_font_bounds"),
    ("empty", "w<=0", "w<0", "contains 0 1 "),
    ("contains", "x>=l", "x>l", "contains 1 1 1 2 "),
    ("progress", "1000000)", "1000001)", "progress 36 250000 "),
    ("bdf test_atlas", "dst[offset]=as_u8(width)", "dst[offset]=0", "atlas "),
    ("resize", "state[LX_HEIGHT]=as_u64(h)", "state[LX_HEIGHT]=as_u64(w)", "session "),
    ("present", "receipt[0]=state[LX_REV]", "receipt[0]=0", "test_lx_publication"),
    ("keyboard", "field!=0", "field==0", "test_lx_session"),
    ("display", "dst[n]=42", "dst[n]=43", "test_lx_paint_order"),
    ("children", "as_i64(ranks[i])<", "false and as_i64(ranks[i])>", "test_lx_paint_order"),
    ("bit", "1<<i", "2<<i", "bit 42 "),
    ("held", "bits>>", "0>>", "held 8 "),
    ("key match", "code>=160", "code>=1", "key 1 1 "),
    ("named chord", "k.len==2: return true", "k.len==2: return false", "chord x4639 "),
    ("edges nearest", "d==2", "d!=2", "remote 3 4294967297 "),
    ("glyph test_glyph", "row==18", "row==17", "glyph 65 "),
    ("scale", "return 1", "return 2", "scale 0 "),
    ("width", "return lx_visible(advance)", "return advance", "width x61 "),
    ("wrap test_wrap", "mode==3", "mode==9", "wrap x612020620a 0 3 "),
    ("opaque", "0xff000000", "0x00000000", "colour 0 "),
    ("faded", "/255", "/254", "colour 4294967295 255 "),
    ("raster test_draw", "colours[3]", "colours[1]", "draw 1 "),
    ("scaled_size test_ppm", "if scale==0: return as_u64(n)", "if scale==0: return 2*as_u64(n)", "ppm 0 "),
    ("answer", "if dropped:", "if not dropped:", "test_lx_once"),
    ("pass", "index==63", "index==62", "test_lx_pass_limit"),
    ("strike", "if tag==5:", "if tag==7:", "test_lx_session_requests"),
    ("control", "if ink: return lx_faded(rgba: LX_INK", "if not ink: return lx_faded(rgba: LX_INK", "test_lx_session_requests"),
    ("pointer", "distance<=", "distance<", "test_lx_contact"),
    ("edit", "n>dst.len or added>dst.len-n", "n>=dst.len or added>=dst.len-n", "test_lx_edits"),
    ("bdf_bits", "digit==16", "digit>=10", "test_lx_bdf_refusal"),
]

def negative_cases(code, replay, data):
    rows=data.splitlines()
    suite=replay(data)
    functions={m[1]:m[0] for m in re.finditer(
        r"^(?:pub )?fn (\w+)\(.*\n(?:  .*\n)*",code+suite,re.M)}
    # Include test helpers without registering the original positive tests.
    parts=[code]+[body for name,body in functions.items()
        if name.startswith("lx_test_") or name=="lx_match"]
    for i,(chain,old,new,key) in enumerate(seeds):
        names=["lx_"+n for n in chain.split()]
        test=key if key.startswith("test_") else "test_lx_"+str(next(
            j for j,row in enumerate(rows) if row.startswith(key)))
        names.append(test)
        for name in names:
            body=functions[name]
            if name==names[0]:
                assert old in body,(name,old)
                body=body.replace(old,new,1)
            for n in names:
                renamed=f"test_lx_fault_{i}" if n==test else f"lx_fault_{i}_{n}"
                body=body.replace(n+"(",renamed+"(")
            parts.append(body)
    return "\n".join(parts)
