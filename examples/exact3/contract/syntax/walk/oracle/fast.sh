# The full replay runs on all three builds in check.sh. For one-off
# faults also expose the very same tests as a native checked module.
awk '/^pub fn test_cs_/ { print "@export_abi" } {print}'  "$1" > trial.lsrk
"$LASER" build trial.lsrk --dev --lean --force-all-checks --emit-abi abi --static-lib libtrial.a > build.log
{
  echo '#include "abi/trial.h"'
  echo 'int main(void) { bool answer = false;'
  sed -n 's/^pub fn \(test_cs_[A-Za-z0-9_]*\)() -> bool:.*/if (laser_\1(\&answer) || !answer) return 1;/p' trial.lsrk
  echo 'return 0; }'
} > trial.c
grep -q 'if (laser_test_' trial.c
cc -ffp-contract=off trial.c libtrial.a -lm -o trial
python3 -c 'import subprocess,sys; sys.exit(subprocess.run(["./trial"], timeout=5).returncode)'
