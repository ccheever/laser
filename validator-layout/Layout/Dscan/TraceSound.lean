import Layout.Dscan.TraceChecks
import Layout.Dscan.EntryChecks

/-! [observed] Connect the finite empty trace to the exact Typing and AccessAt
interfaces. No claim about arbitrary input traces follows from this module.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — bind non-vacuity probes to actual reached states and the frozen relation.
-/
namespace Layout.Dscan.TraceSound
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse TraceChecks EntryChecks
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

abbrev code := SDscan.Split.ExampleData.instructions

theorem empty_decodes : Word.Decodes code pairing.initial := by
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 oldImage pairing.a pairing.initial
    pairing.contract pairing.artifact
  exact SDscan.Fetch.decoded_of_check oldImage code pairing.initial runtime
    SDscan.Split.ExampleStage4.safe SDscan.Split.ExampleStage4.checked

#print axioms empty_decodes

def oldRun : OldExecution pairing := {
  observation := SDscan.Split.ExampleData.observation
  fuel := code.length
  final := Word.execute code pairing.initial
  ran := Word.run_of_decodes code pairing.initial empty_decodes
  normal := by
    change (Word.execute code pairing.initial).machine.pc = (Word.execute code pairing.initial).entry.machine.x 30
    rw [Word.execute_entry]
    exact SDscan.Split.ExampleStage4.returned
  observed := SDscan.Split.ExampleStage4.observed
  dataSafe := Word.dataSafe code pairing.initial rfl empty_decodes SDscan.Split.ExampleStage4.safe
  fetched := Word.fetchedPCsValid oldImage.toArtifact code pairing.initial empty_decodes SDscan.Split.ExampleStage4.inCode
  external := Word.externalReturn oldImage.toArtifact code pairing.initial empty_decodes SDscan.Split.ExampleStage4.inCode
    SDscan.Split.ExampleStage4.returned pairing.artifact.returnAligned pairing.artifact.returnOutside
  stack := Word.spConstant code pairing.initial empty_decodes SDscan.Split.ExampleData.reserved
  link := SDscan.Split.ExampleStage4.abi.2.1
  immutable := Word.execute_immutable code pairing.initial
    (by rw [pairing.artifact.canonical]; exact pairing.contract.2.2.2.2.2.2.2.1) SDscan.Split.ExampleStage4.safe
  abi := SDscan.Split.ExampleStage4.abi
  reserved := Word.reservedConstant code pairing.initial empty_decodes SDscan.Split.ExampleData.reserved }

#print axioms oldRun

def traceEnv : List Instr → AddressUse.Env → Nat → AddressUse.Env
  | _,env,0 => env
  | [],env,_+1 => env
  | i::rest,env,k+1 => traceEnv rest (siteAfter env i) k

@[simp] theorem traceEnv_zero (instructions : List Instr) (env : AddressUse.Env) :
    traceEnv instructions env 0 = env := by cases instructions <;> rfl

theorem trace_terminal (instructions : List Instr) (env : AddressUse.Env)
    (checked : typingCheck instructions env = true) : ExitEnv (traceEnv instructions env instructions.length) := by
  induction instructions generalizing env with
  | nil => exact of_decide_eq_true checked
  | cons i rest ih =>
    exact ih (siteAfter env i) (Bool.and_eq_true_iff.mp checked).2

theorem trace_step (instructions : List Instr) (env : AddressUse.Env) (initial : MState)
    (checked : typingCheck instructions env = true) (path : Word.Decodes instructions initial)
    (k : Nat) (before : k < instructions.length) (s : MState) (i : Instr)
    (reached : FragmentV1Machine.run k initial = some s)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i) :
    siteCheck (traceEnv instructions env k) i = true ∧
      traceEnv instructions env (k+1) = siteAfter (traceEnv instructions env k) i := by
  induction instructions generalizing env initial k with
  | nil => simp at before
  | cons head rest ih =>
    obtain ⟨headChecked,restChecked⟩ := Bool.and_eq_true_iff.mp checked
    cases k with
    | zero =>
      have same : initial = s := Option.some.inj reached
      subst s
      have equal : head = i := Option.some.inj (path.1.symm.trans decoded)
      subst i
      exact ⟨headChecked,by simp [traceEnv]⟩
    | succ k =>
      have tail : FragmentV1Machine.run k (Word.exec head initial) = some s := by
        simpa [FragmentV1Machine.run,Word.step_eq initial head path.1] using reached
      exact ih (siteAfter env head) (Word.exec head initial) restChecked path.2 k
        (by simpa using before) tail

def typing : Typing oldRun := {
  env := traceEnv code entryEnv
  initial := rfl
  step := trace_step code entryEnv pairing.initial actual_empty_typing empty_decodes
  terminal := trace_terminal code entryEnv actual_empty_typing }

#print axioms typing

theorem actual_related_zero : Related oldRun typing 0 pairing.initial entry.initial :=
  related_zero oldRun typing

#print axioms actual_related_zero

end Layout.Dscan.TraceSound
