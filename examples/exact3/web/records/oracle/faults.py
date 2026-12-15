# Keep each independently observable fault in a single batch as well as running kmutate.
faults = [
 ('c=47','c=48','limits'),
 ('if text[i]==10:', 'if text[i]==11:', 'lines'),
 ('WEB_RECORDS_REGION_FALLBACK: u32=1','WEB_RECORDS_REGION_FALLBACK: u32=8','diagnostic'),
 ('No site is published.', 'No site is publishEd.', 'diagnostic'),
 ('\"usage\\",\\"exit_code','\"usagg\\",\\"exit_code','usage'),
 ('pointer=as_u32(split)','pointer=0','compiler'),
 ('No build record was read.', 'No build record was Read.', 'refusal'),
]
