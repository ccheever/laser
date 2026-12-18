-- @ref LLP 0049.019.004#connect-the-portable-loop
-- Compile beside Image.lean from query entry --proof-input --with-source.
-- A single claim for read-only K entries in the partial Arm64 model.
import Image
import Frame
open ArmBlock Laser.Dispatch Laser.Portable

-- A read-only u32 comparison cannot discard an edit or a high result.
theorem sourceSignature : primary.wideResult = false ∧ params.any Param.editable = false := by
  decide +kernel

def clobbers : Frame := ⟨gpr.contains, simd.contains, nzcv⟩
theorem frameCheck : clobbers.check words = true := by decide +kernel

def runSource (e : Env) (s : State) (budget : Nat) :=
  run e.read budget (initial s.r params 0) program

def Agrees (e : Env) (s : State) (pc budget result : Nat) : Prop :=
  s.result = none ∧ s.r (output params) = e.output ∧
  (∀ extra, runSource e s (budget+extra) = .value result) ∧
  ∃ t, Runs words e 0 s pc t ∧ fetch words pc = some .ret ∧
    t.r 0 = 0 ∧ t.result = some result ∧ clobbers.kept s t

theorem connect {e : Env} {s : State} {pc budget result : Nat}
    (empty : s.result = none) (slot : s.r (output params) = e.output)
    (source : runSource e s budget = .value result)
    (machine : ∃ t, Runs words e 0 s pc t ∧ fetch words pc = some .ret ∧
      t.r 0 = 0 ∧ t.result = some result) :
    Agrees e s pc budget result := by
  obtain ⟨t,r,ret,status,value⟩ := machine
  refine ⟨empty,slot,?_,t,r,ret,status,value,Frame.preserved frameCheck r⟩
  intro extra
  unfold runSource at *
  exact (stable (by rw [source]; rfl) extra).trans source
#print axioms connect
