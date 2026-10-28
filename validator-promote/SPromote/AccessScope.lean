import SPromote.Scope
import SPromote.MemoryMachine

/-!
[inferred] The concrete simulation distinguishes public accesses from indirect
accesses to the finitely materialized borrowed cells. Direct frame accesses are
handled by the private-word rewrite theorem. Whole-path scope must come from
the source recipe execution, not from the demand certificate alone.
-- @ref LLP 0002.003#118-s4-the-route — expose the remaining source-footprint interface explicitly.
-/
namespace SPromote.AccessScope
open Validator Showcase.FragmentV1 Lower.FragmentV1

def Class (base : Addr) (words : Nat) (taken : List Nat) (event : Lower.Access) : Prop :=
  MemoryMachine.OutsideArena base words event.addr event.bytes ∨
    (event.bytes = 8 ∧ ∃ offset ∈ taken, event.addr = base+BitVec.ofNat 64 offset)

def Primitive (base : Addr) (words : Nat) (taken : List Nat)
    (instruction : Arm64.Instr) (state : FragmentV1Machine.State) : Prop :=
  match instruction with
  | .memory _ _ _ 6 (.offset _) => True
  | _ => ∀ event ∈ Lower.accesses instruction state.machine, Class base words taken event

def Path (base : Addr) (words : Nat) (taken : List Nat) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [],_ => True
  | instruction::tail,state => Primitive base words taken instruction state ∧
      Path base words taken tail (Word.exec instruction state)

theorem append (base : Addr) (words : Nat) (taken : List Nat)
    (left right : List Arm64.Instr) (state : FragmentV1Machine.State) :
    Path base words taken (left++right) state ↔
      Path base words taken left state ∧ Path base words taken right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [Path,Word.execute]
  | cons instruction tail ih => simp [Path,Word.execute,ih,and_assoc]

theorem public_event (p : Program) (a : EntryInput) (memory : Mem)
    (contract : InputContract p a memory) (state : Showcase.FragmentV1.State)
    (event : Showcase.FragmentV1.Access) (allowed : Showcase.FragmentV1.AccessAllowed p a state event)
    (nonprivate : event.role ≠ .frames) (words : Nat) (extent : p.entry.frameBytes = 8*words) :
    MemoryMachine.OutsideArena a.frames words event.addr event.bytes := by
  obtain ⟨region,member,_name,role,nowrap,lower,upper,_permission⟩ := allowed
  have notFrame : region.role ≠ .frames := by simpa only [role] using nonprivate
  have disjoint := privateFrameRegion_disjoint contract member notFrame
  have frameNoWrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem p a)).1
  rw [privateFrameRegion,extent] at frameNoWrap disjoint
  intro offset bound byte byteBound equal
  have frameAddress := PrivateMemory.byte_toNat a.frames offset (8*words) frameNoWrap bound
  have publicAddress : (event.addr+BitVec.ofNat 64 byte).toNat = event.addr.toNat+byte :=
    Lower.add_toNat _ _ (by dsimp [Region.NoWrap] at nowrap; omega)
  have addresses := congrArg BitVec.toNat equal
  rw [frameAddress,publicAddress] at addresses
  change a.frames.toNat+8*words ≤ region.base.toNat ∨
    region.base.toNat+region.bytes ≤ a.frames.toNat at disjoint
  rcases disjoint with left | right <;> omega

theorem protected_outside (base : Addr) (words : Nat) (taken protected : List Nat)
    (address : Addr) (bytes : Nat) (classified : Class base words taken ⟨true,address,bytes⟩)
    (protectedBounds : ∀ offset ∈ protected, offset+8 ≤ 8*words)
    (privateRead : ∀ offset ∈ taken, Scope.Outside base protected (base+BitVec.ofNat 64 offset) 8) :
    Scope.Outside base protected address bytes := by
  rcases classified with public | ⟨rfl,offset,member,rfl⟩
  · intro byte byteBound offset member other otherBound equal
    apply public (offset+other) (by have := protectedBounds offset member; omega) byte byteBound
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using equal.symm
  · exact privateRead offset member

theorem path_direct (base : Addr) (words : Nat) (taken : List Nat)
    (code : List Arm64.Instr) (state : FragmentV1Machine.State)
    (safeForm : ∀ instruction ∈ code,
      (∃ load size register offset, instruction = .memory load size register 6 (.offset offset)) ∨
      (∀ machine, Lower.accesses instruction machine = [])) : Path base words taken code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction tail ih =>
    refine ⟨?_,ih _ (fun next member => safeForm next (by simp [member]))⟩
    rcases safeForm instruction (by simp) with ⟨load,size,register,offset,rfl⟩ | pure
    · trivial
    · unfold Primitive
      split
      · trivial
      · intro event member
        rw [pure state.machine] at member
        contradiction

end SPromote.AccessScope
