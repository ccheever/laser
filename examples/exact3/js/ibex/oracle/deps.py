from pathlib import Path
import re


def crypto():
    # Retain vendor sources verbatim on disk. Normalize indentation and
    # bind the std UTF-8 call to the snapshot implementation at join time.
    body=Path("vendor/base/digest.lsrk").read_text()
    for name in ["stream","uuid","sha512"]:
        s = Path("vendor/data/crypto",name+".lsrk").read_text()
        s = s.replace("validate_utf8_range(bytes: label, start: 0, end: label.len)",
                      "(base_validate(label)==as_u64(label.len))")
        body += re.sub('(?m)^(  )+', lambda m: '\t'*(len(m[0])//2), s)
    return body
