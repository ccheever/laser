from pathlib import Path
import json,os,shutil,subprocess,sys
def compare(oracle,work,run,count):
    uses=(Path(os.environ['RUST_TREE'])/'contract/cli/src/forma_uses.rs').read_text()
    (work/'reference_span.rs').write_text(uses[uses.index('fn by_span('):uses.index("/// The map's nodes declared")])
    shutil.copy(oracle/'adapter/packet.rs',work/'fp_packet.rs')
    args=(work/'levels.args').read_text().splitlines()
    args=['--edition=2024','-O','-Awarnings','generated.rs','-o','generated','-L','.','-lstatic=forma']+args[6:]
    shutil.copy(oracle/'generated.rs',work)
    (work/'generated.args').write_text('\n'.join(args)+'\n')
    run(['rustc','@generated.args'])
    nums=list(map(int,run(['./generated',str(count)]).split()))
    assert len(nums)==6 and nums[0]==count and nums[1]==256 and all(0<x<count for x in nums[2:]),nums
    print('Generated comparisons per entry',*nums,flush=True)
    return dict(per_entry=nums[0],tag_bytes=nums[1],invalid_utf8=nums[2],truncated=nums[3],name_hits=nums[4],bare_hits=nums[5],
                entries=['cli_fp_reads','cli_names','cli_bare','cli_shown','cli_fp_unband','cli_located','cli_aliases','cli_fp_nodes','cli_hide','cli_fp_plan_sites','cli_fp_role','cli_fp_reference','cli_app_params_shown','cli_fp_message','cli_fp_diagnose'])
if __name__=='__main__':
    w=Path(os.environ['CARGO_TARGET_DIR'])/'fp'
    print(compare(Path('oracle'),w,lambda cmd:subprocess.check_output(cmd,cwd=w,text=True),int(sys.argv[1])))
