import STune.Split.Rows
import STune.ScalarSound
import SClean.SafetyShape

/-!
[inferred] The source overlay has the same region geometry as the target.
Once interpreted addresses agree, permission transport therefore needs only
initialized-byte agreement; register numbers and addressing modes may differ.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport actual access evidence, including indexed addresses.
-/
namespace STune.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def optionalExec (instruction : Option Instr) (state : FragmentV1Machine.State) : FragmentV1Machine.State :=
  match instruction with | none => state | some instruction => Word.exec instruction state

def OptionalSafe (instruction : Option Instr) (state : FragmentV1Machine.State) : Prop :=
  ∀ candidate ∈ instruction.toList, ∀ event ∈ Lower.accesses candidate state.machine,
    FragmentV1Machine.AccessAllowed state event

theorem access_transfer (source target : FragmentV1Machine.State) (event : Lower.Access)
    (regions : source.entry.regions = target.entry.regions)
    (ghosts : ∀ address, source.initialized address = target.initialized address)
    (safe : FragmentV1Machine.AccessAllowed source event) :
    FragmentV1Machine.AccessAllowed target event := by
  obtain ⟨nowrap,region,member,bounded,lower,upper,permission⟩ := safe
  refine ⟨nowrap,region,regions ▸ member,bounded,lower,upper,?_⟩
  cases load : event.load with
  | false => simpa only [load,Bool.false_eq_true,↓reduceIte] using permission
  | true =>
    simp only [load,↓reduceIte] at permission ⊢
    intro byte bound
    rw [←ghosts]
    exact permission byte bound

theorem memory_accesses (state : Arm64.State) (load : Bool) (size : Size)
    (destination base : Reg) (mode : Address) :
    Lower.accesses (.memory load size destination base mode) state =
      [⟨load,(Arm64.address state base mode).1,size.bytes⟩] := rfl

theorem memory_safe (source target : FragmentV1Machine.State) (load : Bool) (size : Size)
    (sourceDestination sourceBase targetDestination targetBase : Reg) (sourceMode targetMode : Address)
    (regions : source.entry.regions = target.entry.regions)
    (ghosts : ∀ address, source.initialized address = target.initialized address)
    (address : (Arm64.address source.machine sourceBase sourceMode).1 =
      (Arm64.address target.machine targetBase targetMode).1)
    (safe : ∀ event ∈ Lower.accesses (.memory load size sourceDestination sourceBase sourceMode) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (.memory load size targetDestination targetBase targetMode) target.machine,
      FragmentV1Machine.AccessAllowed target event := by
  intro event member
  rw [memory_accesses,←address,List.mem_singleton] at member
  subst event
  apply access_transfer source target _ regions ghosts
  exact safe _ (by rw [memory_accesses]; exact List.mem_singleton.mpr rfl)

theorem interpreted_address (source target : Arm64.State)
    (sourceBase targetBase : Reg) (sourceMode targetMode : Address)
    (left right : Nat → SClean.Expressions.Term) (term : SClean.Expressions.Term)
    (environment : SClean.Expressions.Variable → Addr)
    (sourceHolds : SClean.Expressions.Holds left environment source)
    (targetHolds : SClean.Expressions.Holds right environment target)
    (sourceChecked : Symbolic.address sourceBase sourceMode left = some term)
    (targetChecked : Symbolic.address targetBase targetMode right = some term) :
    (Arm64.address source sourceBase sourceMode).1 = (Arm64.address target targetBase targetMode).1 :=
  (ScalarSound.address sourceBase sourceMode left term environment source sourceHolds sourceChecked).symm.trans
    (ScalarSound.address targetBase targetMode right term environment target targetHolds targetChecked)

theorem ghosts_exec (source target : FragmentV1Machine.State) (left right : Instr)
    (ghosts : ∀ address, source.initialized address = target.initialized address)
    (stores : Arm64.Conformance.stores left source.machine = Arm64.Conformance.stores right target.machine) :
    ∀ address, (Word.exec left source).initialized address = (Word.exec right target).initialized address :=
  fun address => SClean.SafetyShape.initialized (fun _ => True) source target left right
    (fun byte _ => ghosts byte) stores address trivial

theorem ghosts_deleted (source target : FragmentV1Machine.State) (instruction : Instr)
    (ghosts : ∀ address, source.initialized address = target.initialized address)
    (stores : Arm64.Conformance.stores instruction source.machine = []) :
    ∀ address, (Word.exec instruction source).initialized address = target.initialized address := by
  intro address
  change (source.initialized address || written instruction source.machine address) = target.initialized address
  simp only [written,stores,List.any_nil,Bool.or_false,ghosts]

theorem initial_regions (run : Run) :
    (Reference.state run.a run.target).entry.regions = run.target.entry.regions := by
  rw [run.entry.canonical]
  rfl

theorem initial_ghosts (run : Run) :
    ∀ address, (Reference.state run.a run.target).initialized address = run.target.initialized address := by
  intro address
  change entryInitialized lexerS3 run.a address = run.target.initialized address
  have ghosts : run.target.initialized = entryInitialized lexerS3 run.a := run.machine.2.1
  exact congrFun ghosts.symm address

end STune.Split.Safety
