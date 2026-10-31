import SDscan.Split.HelperIdent.ContextChecks
import SDscan.Split.HelperIdent.SourceScope
import SDscan.Split.HelperIdent.Prefix
import SDscan.Split.HelperIdent.NormalPins

/-! [inferred] The contextual relation observes all caller/pool bytes outside
the two private callee frames, and only checked live registers/private homes.
It does not equate dead scalar helper spills or byte-at scratch cells.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — relate exactly the live continuation interface.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ignoredSlots : List Nat := (List.range 74).map (fun i => 2224+8*i) ++
  (List.range 74).map (fun i => 8384+8*i)

def Common (a : EntryInput) (address : Addr) : Prop :=
  ReadScope.ByteDomain a address ∧ SPromote.PrivateMemory.Outside a.frames ignoredSlots address

def CellPair (a : EntryInput) (offset : Nat) (source target : FragmentV1Machine.State) : Prop :=
  source.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 =
    target.machine.mem.readLE (a.frames+BitVec.ofNat 64 offset) 8 ∧
  ∀ byte, byte < 8 → source.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) =
    target.initialized (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte)

structure Pair (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  sourceEntry : source.entry = (Reference.state 0 run.a run.target).entry
  targetEntry : target.entry = run.target.entry
  sourcePC : source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)
  targetPC : target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*index)
  sourceBase : source.machine.x 6 = run.a.frames
  targetBase : target.machine.x 6 = run.a.frames
  stack : source.machine.sp = target.machine.sp
  memory : SPromote.MemoryFrame.EqualOn (Common run.a) source target
  live : ∀ q ∈ (row index).live,
    SPromote.WordView.view 3238 run.a.frames source.machine q = SPromote.WordView.view 3238 run.a.frames target.machine q
  homes : ∀ offset ∈ (row index).homes, CellPair run.a offset source target

 theorem ignored_bounds : ∀ offset ∈ ignoredSlots, offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel
 theorem borrowed_distinct : ∀ offset ∈ ignoredSlots, ∀ borrowed ∈ SPromote.Context.proposal.taken, offset ≠ borrowed := by decide +kernel
 theorem private_home_member : ∀ offset ∈ privateHomes, offset ∈ ignoredSlots := by decide +kernel

 theorem classified_outside (a : EntryInput) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (event : Lower.Access) (scope : FrameScope.Classified a.frames event) (byte : Nat) (bound : byte < event.bytes) :
    SPromote.PrivateMemory.Outside a.frames ignoredSlots (event.addr+BitVec.ofNat 64 byte) := by
  intro offset member j jb equal
  have info := ignored_bounds offset member
  rcases scope with data | borrowed
  · have numeric := SPromote.PrivateMemory.byte_toNat a.frames (offset+j) 25904 nowrap (by omega)
    rw [←equal] at numeric
    exact data byte bound (by rw [numeric]; omega)
  · obtain ⟨size,cell,cellMember,address⟩ := borrowed
    rw [size] at bound
    have cellInfo := Typing.borrowed_bounds cell cellMember
    let l : Fin 3238 := ⟨cell/8,by omega⟩
    let r : Fin 3238 := ⟨offset/8,by omega⟩
    have leq : 8*l.val = cell := by dsimp [l]; omega
    have req : 8*r.val = offset := by dsimp [r]; omega
    have different : l ≠ r := by
      intro same
      exact borrowed_distinct offset member cell cellMember (by rw [←leq,←req,same])
    have unequal := SPromote.PrivateMemory.slot_bytes_disjoint a.frames 3238 nowrap l r different byte j bound jb
    rw [leq,req] at unequal
    apply unequal
    rw [address] at equal
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using equal

 theorem cell_outside (a : EntryInput) (nowrap : a.frames.toNat+25904 ≤ 2^64)
    (offset : Nat) (aligned : offset%8 = 0) (bounded : offset+8 ≤ 25904)
    (outside : offset ∉ ignoredSlots) (byte : Nat) (bound : byte < 8) :
    SPromote.PrivateMemory.Outside a.frames ignoredSlots (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 byte) := by
  intro other member j jb equal
  have info := ignored_bounds other member
  let l : Fin 3238 := ⟨offset/8,by omega⟩
  let r : Fin 3238 := ⟨other/8,by omega⟩
  have leq : 8*l.val = offset := by dsimp [l]; omega
  have req : 8*r.val = other := by dsimp [r]; omega
  have different : l ≠ r := by
    intro same
    have eq : offset = other := by rw [←leq,←req,same]
    exact outside (eq ▸ member)
  have unequal := SPromote.PrivateMemory.slot_bytes_disjoint a.frames 3238 nowrap l r different byte j bound jb
  rw [leq,req] at unequal
  exact unequal (by simpa only [BitVec.ofNat_add,BitVec.add_assoc] using equal)

 theorem register (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Pair run index source target) (q : Fin 31) (member : q.val ∈ (row index).live) :
    source.machine.x q = target.machine.x q := by
  simpa only [SPromote.WordView.register] using pair.live q.val member

 theorem flags (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Pair run index source target) (member : 32 ∈ (row index).live) : source.machine.flags = target.machine.flags := by
  apply SPromote.WordView.flagsWord_injective
  simpa only [SPromote.WordView.flags] using pair.live 32 member

#print axioms classified_outside
end SDscan.Split.HelperIdent.Contextual
