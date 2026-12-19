-- @ref LLP 0049.017.011#moving-data-across-branches
namespace Trail.Fare
open ArmBlock Region
set_option maxHeartbeats 12000000
set_option maxRecDepth 16384

theorem sameProgram : reader.source = FareLoop.Trail.reader.source := rfl

def matchAt (name : String)
    (a : (FareLoop.Trail.reader.location? name).isSome := by decide +kernel)
    (b : (reader.location? name).isSome := by decide +kernel) :=
  ((FareLoop.Trail.reader.location? name).get a,(reader.location? name).get b)

-- Enter the arithmetic part after address formation and both loads
-- in the full block, and after address formation and one load in quad.
def schedule : Ports :=
  [(0,0),matchAt "block",matchAt "combine16",matchAt "quad",matchAt "combine4",
   matchAt "reduce",matchAt "test",matchAt "done",matchAt "invalid"] ++
  (Path.returns FareLoop.Trail.reader.words).zip (Path.returns reader.words)

#eval Report.issues FareLoop.Trail.reader.words reader.words schedule 24

theorem planned : Valid FareLoop.Trail.reader.words reader.words schedule := by
  align_blocks 24

theorem moved {e s w k u}
    (run : Edit.Runs FareLoop.Trail.reader.words e 0 s w k u)
    (hit : fetch FareLoop.Trail.reader.words k = some .ret) :
    ∃ j, Edit.Runs reader.words e 0 s w j u ∧ fetch reader.words j = some .ret :=
  atReturn planned (by decide +kernel) (by decide +kernel) run hit

#print axioms sameProgram
#print axioms planned
#print axioms moved
end Trail.Fare
