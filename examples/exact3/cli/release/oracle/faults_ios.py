"""Every mutant gets its own copy of the controller and one independent witness."""
from batch import refuse


def mutations(run, body, tests):
    seeds = [
        ('default sdk', 'b"device"', 'b"simulator"', '0_0'),
        ('release skips metadata', 'phase==2 and info[1]==0', 'phase==2 and info[1]!=0', '12_2'),
        ('source finding', 'b"stamp.compile-failed"', 'b"stamp.other"', '2_4'),
        ('stamp refusal', 'b"stamp.signing"', 'b"stamp.other"', '7_6'),
        ('release gate', 'if info[1]!=0: return xcli_ios_refuse', 'if info[1]==0: return xcli_ios_refuse', '13_3'),
        ('plan before release', 'if info[2]!=0: return xcli_ios_result', 'if info[2]==0: return xcli_ios_result', '12_3'),
        ('blocked stamp', 'if not ready: return', 'if ready: return', '4_4'),
        ('blocker separator', 'b"; "', 'b", "', '4_4'),
        ('host label', 'b"host_id"', 'b"engine"', '36_4'),
        ('host required', 'ready and id!=0', 'ready or id!=0', '47_4'),
        ('store policy', 'b"app-store"', 'b"other"', '0_6'),
        ('output root', 'b".exact/build/ios/"', 'b".exact/build/"', '0_5'),
        ('signing gate', 'macos: info[4]!=0)==2', 'macos: info[4]!=0)==1', '33_4'),
        ('allow unpinned', 'x: info[7]', 'x: info[6]', '0_5'),
        ('product summary', 'b", signed): stamped "', 'b", signed): built "', '0_6'),
        ('product paths', 'key: b"cohort_path"', 'key: b"product_path"', '24_6'),
    ]
    return refuse(run, body, tests, ['ios'], [(label, a, b, 'ios_' + case)
                   for label, a, b, case in seeds], 8, 'release')
