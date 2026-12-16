"""Seed a separate copy of the affected call path for each named case."""
from pathlib import Path
import json,os,re
from arms import assemble

JUDGE=[
    ("cr_separator","gm_decimal_page","b<=13","b<13"),
    ("span_panic_order","gm_bad_line","r: c[i])<0.0","r: c[i])<=0.0"),
    ("span_panic_order","gm_bad_line",">gm_number(s:, r: c[6])",">=gm_number(s:, r: c[6])"),
    ("work_mode","gm_admit","mode==2 or mode==5","mode!=2 or mode==5"),
    ("work_mode","gm_admit","n==GM_SHORT or mode==2","n==GM_SHORT and mode==2"),
    ("last_report_loan","gm_publish","if c==GM_SHORT:","if false:"),
    ("trailing_space","gm_split","end>start","end>=start"),
    ("bare_cr","gm_line","if end<s.len:","if end<=s.len:"),
    ("bare_cr","gm_line","if end<s.len:","if true:"),
    ("unsigned_counts","gm_num","is_signed: false","is_signed: true"),
    ("decimal_growth","gm_fixed","if exp<1075:","if true:"),
    ("decimal_growth","gm_fixed","carry!=0","carry==0"),
    ("decimal_carry","gm_fixed","if i==n:","if false:"),
    ("decimal_carry","gm_fixed","p>d.len or d.len-p<n+1","false"),
    ("negative_median","gm_order gm_middle","(bits>>63)!=0","false"),
    ("launch_count","gm_launch gm_parse_time gm_readings","n!=6 and n!=8","false"),
    ("frame_tag","gm_parse_time gm_readings","n==12 and","n==12 or"),
    ("exact_reasons","gm_report","n>reasons.len-off","n>=reasons.len-off"),
    ("invalid_before_unread","gm_report","p>=GM_SHORT-1","p>GM_SHORT-1"),
    ("span_limit","gm_launch gm_parse_time gm_readings","submission+device>whole","submission+device>=whole"),
    ("max_submission","gm_number gm_launch gm_parse_time gm_readings","x<=1.7976931348623157e308","x<1.7976931348623157e308"),
    ("load_infinity","gm_number gm_triple gm_parse_time gm_readings","x>=0.0 and","x>=0.0 or"),
    ("decimal_ties","gm_fixed","a[0]%2==1","a[0]%2==0"),
    ("load_retry","gm_report","n==GM_SHORT","false"),
    ("invalid_numbers","gm_number gm_launch gm_parse_time gm_readings","x>=0.0 and","x>=0.0 or"),
    ("verdict_buffer","gm_verdict","j>=3","true"),
    ("capacity_limit","gm_capacities","i<keys.len","i<=keys.len"),
    ("signed_slot","gm_collect","plus: true","plus: false"),
    ("short_median","gm_medians","v.len<9","v.len<=9"),
    ("reason_loan","gm_describe","the record holds no held set","no held set"),
    ("large_cycles","gm_met","as_u32(a)<=as_u32(b)","as_u32(a)<as_u32(b)"),
    ("debug_text","gm_quote","x==13","x==14"),
    ("wide_3","gm_wide_met","return 1","return 0"),
    ("wide_5","gm_wide_said","a block of 100","a block of 99"),
    ("wide_8","gm_wide_ratio","gm_float128(lo: a","gm_float128(lo: c"),
    ("short_reports","gm_evidence","words.len<36","words.len<35"),
]
FIXTURE=[
    ("many_commands","gm_more","j.left+=page.left","j.left+=1"),
    ("rank_pages","gm_select_page","(hi+lo)/2.0","(hi+lo)/3.0"),
    ("wire_pages","gm_scalar_done gm_wire_page","x==gd_Command_ReadTexture","x!=gd_Command_ReadTexture"),
    ("canvas_2","gm_canvas","c: 9","c: 8"),
    ("read_1","gm_read","into: 1","into: 0"),
    ("quad","gm_quad_frame","c: 23","c: 24"),
    ("pipeline_4","gm_pipelines",'b"vsfs"','b"fsvs"'),
    ("variant_true_2","gm_variant","GM_PAINTER_KEYS","GM_QUADS_KEYS"),
    ("variant_false_1","gm_variant","GM_QUADS_KEYS","GM_PAINTER_KEYS"),
    ("spread_2","gm_spread",")/2.0",")/3.0"),
    ("block","gm_average","job.wall-job.cpu","job.wall"),
    ("drain","gm_polled","wall>=10000000000","wall>10000000000"),
    ("first","gm_reply","generation!=1","generation==1"),
    ("reply_precedence","gm_reply","j.mode==3 and id!=j.id","false"),
    ("wire_header_priority","gm_wire_page","w[2]<4","false"),
    ("readback","gm_run","count+=1","count+=2"),
    ("readback","gm_polled","wall>=30000000000","wall>30000000000"),
    ("readback","gm_yielded","j.action=5","j.action=2"),
    ("pixels","gm_pixel_result gm_check","green!=3200","green!=3201"),
    ("quad_wire","gm_decode_quad","job.left+=1","job.left+=2"),
]
def suite(work,run,group):
    fixture=group=="fixture"
    body=assemble("fixture.order" if fixture else "order")
    if not fixture:
        for name in ("wide","pages","admit","stream"):
            body+=Path(name+".lsrk").read_text().replace("pub record ","record ")
    files=["session_tests","samples","chunk_tests","wire_pages","overflow"] if fixture else ["edges","wide","limits","regress","stream_regress"]
    tests="".join(Path("oracle/"+f+".lsrk").read_text() for f in files)
    if fixture: body+=tests.split("pub fn test_")[0]
    functions={m[1]:m[0] for m in re.finditer(r"^fn (\w+)\([^\n]*\n(?:\t[^\n]*\n)*",re.sub(r"(?m)^pub fn ","fn ",body+tests),re.M)}
    expected={}
    for i,(test,chain,old,new) in enumerate(FIXTURE if fixture else JUDGE):
        names=chain.split()
        key=f"test_fault_{i}_{test}"
        pieces=[functions[name] for name in names]+[functions["test_"+test]]
        assert old in pieces[0],(test,old)
        pieces[0]=pieces[0].replace(old,new)
        for name in names:
            pieces=[p.replace(name+"(",name+"_fault_"+str(i)+"(") for p in pieces]
        pieces[-1]=pieces[-1].replace("fn test_"+test+"(","pub fn "+key+"(")
        body+="\n"+"\n".join(pieces)
        expected[key]=[names[0],old,new]
    path=work/("faults_"+group+".lsrk")
    path.write_text(body)
    result=json.loads(run(os.environ["LASER"],"test",path,"--pilot-fuel","200000000","--native-timeout-ms","3600000","--json",reject=True))
    entry,=result["entries"]
    assert entry["status"]=="complete" and result["fuel_exhausted"]==0,entry.get("error")
    refused={case["name"] for case in entry["tests"] if case["status"]=="failed"}
    assert refused==set(expected),(set(expected)-refused,refused-set(expected))
    return expected
