import SPromote.ScopeTrace
import S4Homes.R3.HomeTransport

/-!
[inferred] Scope of actual wide home recipes. Direct frame accesses are
recognized syntactically; indirect accesses retain an explicit borrowed origin.
-- @ref LLP 0002.003#118-s4-the-route — preserve borrowed ancestor cells when strengthening lowering traces.
-/
namespace SPromote.HomeScope
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Recipe
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem no_access (frame code : Addr) (instructions : List Arm64.Instr) (state : FragmentV1Machine.State)
    (pure : ∀ instruction ∈ instructions, ∀ rawState, Lower.accesses instruction rawState = []) :
    AccessClass.Path frame code Context.proposal.taken instructions state := by
  induction instructions generalizing state with
  | nil => trivial
  | cons instruction rest ih =>
    refine ⟨?_,ih (Word.exec instruction state) (fun next member rawState => pure next (List.mem_cons_of_mem _ member) rawState)⟩
    have empty := pure instruction List.mem_cons_self state.machine
    unfold AccessClass.Primitive
    split
    · trivial
    · intro event member
      rw [empty] at member
      contradiction

theorem direct (frame code : Addr) (load : Bool) (rt : Fin 31) (offset : Nat) (state : FragmentV1Machine.State)
    (aligned : offset%8 = 0) (bound : offset < 32768) :
    AccessClass.Path frame code Context.proposal.taken (compactMemoryAt load .x rt 6 offset) state := by
  have immediate : directOffset .x offset = true := by
    simp only [directOffset,Arm64.Size.bytes,decide_eq_true_eq]
    omega
  rw [compactMemoryAt,immediate]
  exact ⟨trivial,trivial⟩

theorem borrowed (frame code : Addr) (load : Bool) (rt : Fin 31) (state : FragmentV1Machine.State)
    (offset : Nat) (member : offset ∈ Context.proposal.taken) (address : state.machine.x 16 = frame+BitVec.ofNat 64 offset) :
    AccessClass.Path frame code Context.proposal.taken (compactMemoryAt load .x rt 16 0) state := by
  change (∀ event ∈ [({load := load,addr := state.machine.x 16+0,bytes := 8} : Lower.Access)],
    AccessClass.Classified frame code Context.proposal.taken event) ∧ True
  refine ⟨?_,trivial⟩
  intro event eventMember
  have same := List.mem_singleton.mp eventMember
  subst event
  exact Or.inr ⟨rfl,offset,member,(BitVec.add_zero _).trans address⟩

theorem indirect (frame code : Addr) (load : Bool) (rt : Fin 31) (layout : FunctionFrame) (home : Home)
    (state : FragmentV1Machine.State) (base : state.machine.x 6 = frame)
    (aligned : (layout.offset+home.offset)%8 = 0) (bound : layout.offset+home.offset < 32768)
    (origin : ∃ offset ∈ Context.proposal.taken,
      state.machine.mem.readLE (frame+BitVec.ofNat 64 (layout.offset+home.offset)) 8 = frame+BitVec.ofNat 64 offset) :
    AccessClass.Path frame code Context.proposal.taken
      (compactMemoryAt true .x 16 6 (layout.offset+home.offset) ++ compactMemoryAt load .x rt 16 0) state := by
  apply (AccessClass.append frame code Context.proposal.taken _ _ state).mpr
  refine ⟨direct frame code true 16 _ state aligned bound,?_⟩
  obtain ⟨offset,member,pointer⟩ := origin
  apply borrowed frame code load rt _ offset member
  rw [Word.execute_machine,compactMemoryAt_load _ .x _ _ _ (by decide) (by decide),base]
  exact pointer

theorem read_home (frame code : Addr) (layout : FunctionFrame) (home : Home) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = frame) (aligned : (layout.offset+home.offset)%8 = 0)
    (bound : layout.offset+home.offset < 32768)
    (origin : home.indirect = true → ∃ offset ∈ Context.proposal.taken,
      state.machine.mem.readLE (frame+BitVec.ofNat 64 (layout.offset+home.offset)) 8 = frame+BitVec.ofNat 64 offset) :
    AccessClass.Path frame code Context.proposal.taken (S4Homes.R3.readHomeCode layout home) state := by
  unfold S4Homes.R3.readHomeCode
  split
  · rename_i indirectHome
    exact indirect frame code true 0 layout home state base aligned bound (origin indirectHome)
  · cases register : home.register with
    | some register =>
      apply no_access
      intro instruction member rawState
      have same := List.mem_singleton.mp member
      subst instruction
      rfl
    | none => exact direct frame code true 0 _ state aligned bound

theorem write_home (frame code : Addr) (layout : FunctionFrame) (home : Home) (state : FragmentV1Machine.State)
    (base : state.machine.x 6 = frame) (aligned : (layout.offset+home.offset)%8 = 0)
    (bound : layout.offset+home.offset < 32768)
    (origin : home.indirect = true → ∃ offset ∈ Context.proposal.taken,
      state.machine.mem.readLE (frame+BitVec.ofNat 64 (layout.offset+home.offset)) 8 = frame+BitVec.ofNat 64 offset) :
    AccessClass.Path frame code Context.proposal.taken (S4Homes.R3.writeHomeCode layout home) state := by
  unfold S4Homes.R3.writeHomeCode
  split
  · rename_i indirectHome
    exact indirect frame code false 0 layout home state base aligned bound (origin indirectHome)
  · cases register : home.register with
    | some register =>
      apply no_access
      intro instruction member rawState
      have same := List.mem_singleton.mp member
      subst instruction
      rfl
    | none => exact direct frame code false 0 _ state aligned bound

#print axioms indirect
#print axioms read_home
#print axioms write_home
end SPromote.HomeScope
