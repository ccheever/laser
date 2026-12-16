# Imported rows and their operations

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2, seed 1, first 40
faults. The command was `kmutate owners.lsrk --root . --run './check.sh replay' --timeout 240`.
The same command on rows.lsrk found no mutation sites. The older
implementation files retain the samples and pin under ../refresh.

The initial replay had four survivors and two timeouts. Two stricter
search loops did not terminate on equal midpoints. The final replay
starts the reverse-directory test with a lookup above the largest key
and an append at the end. It also checks the full fan buffer, every
containment plane and pair ordering with conflicting high and low keys.
The final tool run rejected 38 of 40, with no timeout. The tool reports
nonzero exits as refusals. The separate named mutation gate requires a
complete test report and a failing assertion.

* Line 95 swaps two equal keys. See mutation-survivors.tsv.
* Line 230 weakens the length contract. A K caller must meet the
  precondition. `python3 -B oracle/contract.py` exercises the native ABI
  directly and checks the clean and mutated archives. The mutant returns
  Ok(1) for the duplicate name without its required block, where the
  unmodified archive returns ContractViolation. See contract.txt.

The manifest covers the final K implementation, replay inputs, driver
and vendor tree. It describes this sample only.
