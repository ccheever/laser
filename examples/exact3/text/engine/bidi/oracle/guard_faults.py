"""Reapply nonequivalent sweep survivors in the fast replay."""
faults=[
    ("hyphen_limit","if level==255: q[6]=256","if false: q[6]=256"),
    ("pdf_overflow","if q[0]==0:\n\t\t\tif q[1]>0:","if true:\n\t\t\tif q[1]>0:"),
]
faults.extend([
    ("upper_z","cp<=90","cp<90"),("lower_z","cp<=122","cp<122"),
    ("del","before<127","before<=127"),
])
for width in ("A","W","F"):
    faults.append(("width_"+width,"width==TT_EA_"+width,"width!=TT_EA_"+width))
for i,cp in enumerate(("0xff1a","0xff1b","0xff65","0x203c","0xff01","0xff1f")):
    left="or after=="+cp
    faults.append(("kana_"+str(i),left,"and after=="+cp))
faults.append(("double_punctuation","or (after>=0x2047","and (after>=0x2047"))
faults.extend([
    ("stream_bounds","x.size-x.cursor or as_u64(ahead.len)","x.size-x.cursor and as_u64(ahead.len)"),
    ("stream_renew","offset==as_u64(input.len)","false"),
    ("stream_utf8","cp=as_u32(raw)\n\t\t\tif cp==TE_ABSENT: return -1","cp=as_u32(raw)\n\t\t\tif false: return -1"),
])
faults.extend([
    ("visited","if runs.at(next).visited==0:","if true:"),
    ("page_scan","while pos<text.len:\n\t\tif text[pos]>=128: j.ascii=0","while false:\n\t\tif text[pos]>=128: j.ascii=0"),
    ("eligible","if pages.eligible==0:","if false:"),
    ("page_end","if pages.scanned==j.size:","if pages.scanned!=j.size:"),
    ("page_ascii","if j.ascii!=0: part=te_bidi_part","if false: part=te_bidi_part"),
    ("page_emit","if j.emit!=0: pages.charges","if true: pages.charges"),
])
