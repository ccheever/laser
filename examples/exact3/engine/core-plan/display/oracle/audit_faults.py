"""Named audit mutations. M6 now targets the extracted arithmetic guard."""
FAULTS = {
    "M1": ("steps>256", "steps>255"),
    "M2": ("a[2]==a[5] and a[3]==a[6]", "a[2]==a[6] and a[3]==a[5]"),
    "M3": ("if pos!=a.len: return CP_DISPLAY_NONE\n\t// Track invalidation",
           "if false: return CP_DISPLAY_NONE\n\t// Track invalidation"),
    "M4": ("for i in 0..<128:", "for i in 0..<127:"),
    "M5": ("a[i+9]==10000", "a[i+9]==10001"),
    "M6": ("size>limit-pos", "pos+size>limit"),
    "M7": ("w[0]=a[2]+1", "w[0]=a[2]"),
    "M8": ("code==0xffffffff or code==40", "code==0xffffffff"),
}
