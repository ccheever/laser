import SPromote.PrivateMemory
import Validator.Lower.FragmentV1.Simulation.Frames.CellAddress
import S4Homes.Recipe.Data.Memory

/-!
[inferred] The memory adapter needs a footprint witness for every unchanged
access. Public IR events and resolved non-promoted ancestor cells provide
reusable witnesses; a bare machine DataSafe proposition is insufficient.
-- @ref LLP 0002.003#118-s4-the-route — retain public/borrowed memory while promoted backing cells may differ.
-/
namespace SPromote.Scope
open Validator Showcase.FragmentV1 Lower.FragmentV1

def Outside (base : Addr) (slots : List Nat) (address : Addr) (bytes : Nat) : Prop :=
  ∀ byte, byte < bytes → PrivateMemory.Outside base slots (address+BitVec.ofNat 64 byte)

theorem direct_slot (base : Addr) (words : Nat) (slots : List Nat)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (aligned : ∀ offset ∈ slots, offset % 8 = 0)
    (bounded : ∀ offset ∈ slots, offset+8 ≤ 8*words)
    (index : Fin words) (unpromoted : 8*index.val ∉ slots) :
    Outside base slots (base+BitVec.ofNat 64 (8*index.val)) 8 := by
  intro byte byteBound offset member other otherBound
  let target : Fin words := ⟨offset/8, by have := bounded offset member; omega⟩
  have sameOffset : 8*target.val = offset := by
    have := aligned offset member
    dsimp [target]
    omega
  have different : index ≠ target := by
    intro equal
    have same : 8*index.val = offset := by rw [equal,sameOffset]
    exact unpromoted (same ▸ member)
  simpa only [BitVec.ofNat_add, BitVec.add_assoc, sameOffset] using
    PrivateMemory.slot_bytes_disjoint base words nowrap index target different byte other byteBound otherBound

theorem public_event (p : Program) (a : EntryInput) (memory : Mem)
    (contract : InputContract p a memory) (state : Showcase.FragmentV1.State)
    (event : Showcase.FragmentV1.Access) (allowed : Showcase.FragmentV1.AccessAllowed p a state event)
    (nonprivate : event.role ≠ .frames) (slots : List Nat)
    (bounded : ∀ offset ∈ slots, offset+8 ≤ p.entry.frameBytes) :
    Outside a.frames slots event.addr event.bytes := by
  obtain ⟨region,member,_name,role,nowrap,lower,upper,_permission⟩ := allowed
  have nonframe : region.role ≠ .frames := by simpa only [role] using nonprivate
  have disjoint := privateFrameRegion_disjoint contract member nonframe
  have frameNoWrap := (contract.2.2.2.2.2.2.1 _ (privateFrameRegion_mem p a)).1
  intro byte bound
  have inside : region.Contains (event.addr+BitVec.ofNat 64 byte) := by
    rw [Region.Contains, Lower.add_toNat _ _ (by dsimp [Region.NoWrap] at nowrap; omega)]
    omega
  apply PrivateMemory.outside_of_region a.frames slots region p.entry.frameBytes frameNoWrap bounded _ _ inside
  simpa only [Region.Disjoint, privateFrameRegion, or_comm] using disjoint

theorem public_machine_event {p : Program} {image : Image} {a : EntryInput} {ir : Config}
    {machine : FragmentV1Machine.State}
    (related : S4Homes.R3.DataRel p image a ir machine)
    (event : Showcase.FragmentV1.Access)
    (allowed : Showcase.FragmentV1.AccessAllowed p a ir.state event)
    (nonprivate : event.role ≠ .frames) (slots : List Nat)
    (bounded : ∀ offset ∈ slots, offset+8 ≤ p.entry.frameBytes) :
    FragmentV1Machine.AccessAllowed machine ⟨!event.write,event.addr,event.bytes⟩ ∧
      Outside a.frames slots event.addr event.bytes := by
  obtain ⟨pc,stateRelated⟩ := related
  exact ⟨S4Homes.Recipe.Data.source_access_machine ⟨pc,stateRelated⟩ allowed nonprivate,
    public_event p a _ stateRelated.entryContract ir.state event allowed nonprivate slots bounded⟩

theorem resolved_cell (image : Image) (a : EntryInput) (ir : Config) (cell : Nat) (ty : Ty)
    (address : Addr) (owner : Simulation.Frames.CellAddress image a ir cell ty address)
    (words : Nat) (slots : List Nat) (nowrap : a.frames.toNat+8*words ≤ 2^64)
    (aligned : ∀ offset ∈ slots, offset % 8 = 0)
    (bounded : ∀ offset ∈ slots, offset+8 ≤ 8*words)
    (ownerAligned : (owner.layout.offset+owner.home.offset) % 8 = 0)
    (ownerBound : owner.layout.offset+owner.home.offset+8 ≤ 8*words)
    (unpromoted : owner.layout.offset+owner.home.offset ∉ slots) :
    Outside a.frames slots address 8 := by
  let index : Fin words := ⟨(owner.layout.offset+owner.home.offset)/8, by omega⟩
  have same : 8*index.val = owner.layout.offset+owner.home.offset := by
    dsimp [index]
    omega
  rw [owner.address]
  change Outside a.frames slots (a.frames+BitVec.ofNat 64 (owner.layout.offset+owner.home.offset)) 8
  rw [← same]
  apply direct_slot a.frames words slots nowrap aligned bounded index
  simpa only [same] using unpromoted

def Path (base : Addr) (slots : List Nat) : List Arm64.Instr → FragmentV1Machine.State → Prop
  | [], _ => True
  | instruction :: tail, state =>
    (∀ event ∈ Lower.accesses instruction state.machine, Outside base slots event.addr event.bytes) ∧
      Path base slots tail (Word.exec instruction state)

theorem path_append (base : Addr) (slots : List Nat) (left right : List Arm64.Instr)
    (state : FragmentV1Machine.State) :
    Path base slots (left++right) state ↔
      Path base slots left state ∧ Path base slots right (Word.execute left state) := by
  induction left generalizing state with
  | nil => simp [Path,Word.execute]
  | cons instruction tail ih => simp [Path,Word.execute,ih,and_assoc]

theorem path_no_access (base : Addr) (slots : List Nat) (code : List Arm64.Instr)
    (state : FragmentV1Machine.State)
    (pure : ∀ instruction ∈ code, ∀ machine, Lower.accesses instruction machine = []) :
    Path base slots code state := by
  induction code generalizing state with
  | nil => trivial
  | cons instruction tail ih =>
    refine ⟨?_,ih (Word.exec instruction state) (fun next member machine => pure next (by simp [member]) machine)⟩
    intro event member
    rw [pure instruction (by simp) state.machine] at member
    contradiction

theorem field_load (base : Addr) (slots : List Nat) (ty : Ty)
    (state : FragmentV1Machine.State) (address : Addr) (atAddress : state.machine.x 0 = address)
    (footprint : Outside base slots address ty.bytes) :
    Path base slots (Recipe.fieldLoad ty) state := by
  cases ty with
  | bool =>
    simpa [Recipe.fieldLoad, Recipe.compactMemoryAt, Recipe.directOffset_zero, Recipe.scalarSize,
      Recipe.booleanizeB, Recipe.compareZeroB, Path, Lower.accesses, Arm64.address, Recipe.read_reg,
      atAddress, Arm64.Size.bytes, Ty.bytes] using footprint
  | int width sign kind =>
    cases width <;>
      simpa [Recipe.fieldLoad, Recipe.compactMemoryAt, Recipe.directOffset_zero, Recipe.scalarSize,
        Path, Lower.accesses, Arm64.address, Recipe.read_reg, atAddress,
        Arm64.Size.bytes, Ty.bytes, Width.bits] using footprint
  | lane128 =>
    simpa [Recipe.fieldLoad, Recipe.compactMemoryAt, Recipe.directOffset_zero, Recipe.scalarSize,
      Path, Lower.accesses, Arm64.address, Recipe.read_reg, atAddress,
      Arm64.Size.bytes, Ty.bytes] using footprint

#print axioms direct_slot
#print axioms public_machine_event
#print axioms field_load
end SPromote.Scope
