import SClean.LaneGuard
import SClean.ReadRelocation

/-!
[inferred] Complete lane-address transport shares the same descriptor and
heap invariants as field accesses. Bounds cover all sixteen bytes before any
read or write, including a relocated constant buffer.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve encoded lane checks in the frozen IR interpreter.
-/
namespace SClean.LaneAccess
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions PoolFrames
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def result (move : Addr → Addr) (value : Buffer × Addr × Bool) : Buffer × Addr × Bool :=
  (buffer move value.1,AccessRelocation.moveAddress move value.1 value.2.1,value.2.2)

theorem address (move : Addr → Addr) (b : Buffer) (offset : Nat) :
    LaneGuard.address (buffer move b) offset = AccessRelocation.moveAddress move b (LaneGuard.address b offset) := by
  have relocated := AccessRelocation.address move b sourceLayout PoolAccess.byteField offset
  simpa only [AccessComputations.address,LaneGuard.address,sourceLayout,PoolAccess.byteField,Nat.mul_one,Nat.add_zero] using relocated

theorem guards (move : Addr → Addr) (p : Program) (a : EntryInput) (f : Frame) (source target : State)
    (facts : LocalAccess.Facts move p a f source target) (name : Name) (b : Buffer) (found : f.buffer name = .ok b)
    (layout : Layout) (layoutFound : p.layout b.layout = .ok layout) (offset : Nat) (write : Bool) :
    LaneGuard.checked b layout offset source write = LaneGuard.checked (buffer move b) layout offset target write := by
  have member := BufferDescriptors.buffer_member f name b found
  by_cases role : b.role = .constant
  · obtain ⟨layoutEq,length,nowrap,targetNoWrap,initialized,targetInit,bytes⟩ := facts.pool b member role
    have actualLayout : p.layout b.layout = .ok sourceLayout := by rw [layoutEq]; exact facts.program.2.2.2.2.2.2.2.1
    have sameLayout := Except.ok.inj (layoutFound.symm.trans actualLayout)
    subst layout
    rw [LaneGuard.pool_checked b source offset write role length nowrap initialized,
      LaneGuard.pool_checked (buffer move b) target offset write (by exact role) (by exact length)
        (by simpa only [buffer,role,↓reduceIte] using targetNoWrap)
        (by simpa only [buffer,role,↓reduceIte] using targetInit)]
  · rw [AccessComputations.nonconstant move b role]
    exact LaneGuard.public_equal p a b layout offset source target facts.publicBytes (facts.geometry b member) role layoutFound write

theorem access (move : Addr → Addr) (p : Program) (a : EntryInput) (f : Frame) (source target : State)
    (facts : LocalAccess.Facts move p a f source target) (name : Name) (offset : Expr) (write : Bool) :
    laneAddress p (frame move f) target name offset write = (laneAddress p f source name offset write).map (result move) := by
  cases found : f.buffer name with
  | error message => simp [laneAddress,PoolExpressions.lookup,found,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
  | ok b =>
    have moved : (frame move f).buffer name = .ok (buffer move b) := by rw [PoolExpressions.lookup,found]; rfl
    cases layoutEq : p.layout b.layout with
    | error message => simp [laneAddress,found,moved,AccessRelocation.buffer_layout,layoutEq,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
    | ok layout =>
      cases valid : layout.valid with
      | false => simp [laneAddress,found,moved,AccessRelocation.buffer_layout,layoutEq,valid,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
      | true =>
        have evalEq := PoolExpressions.expression move f source target facts.cells offset
        cases evaluated : eval f source offset with
        | error message => simp [laneAddress,found,moved,AccessRelocation.buffer_layout,layoutEq,valid,evalEq,evaluated,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
        | ok value =>
          cases numeric : value.asNat with
          | error message => simp [laneAddress,found,moved,AccessRelocation.buffer_layout,layoutEq,valid,evalEq,evaluated,numeric,Except.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map,Bind.bind,Except.bind,Pure.pure,Except.pure,Functor.map]
          | ok i =>
            have guardEq := guards move p a f source target facts name b found layout layoutEq i write
            simp only [laneAddress,found,moved,AccessRelocation.buffer_layout,layoutEq,valid,evalEq,evaluated,numeric,
              Bool.not_true,Bool.false_eq_true,↓reduceIte,Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map]
            apply congrArg Except.ok
            change (buffer move b,LaneGuard.address (buffer move b) i,LaneGuard.checked (buffer move b) layout i target write) =
              result move (b,LaneGuard.address b i,LaneGuard.checked b layout i source write)
            rw [address,←guardEq]
            rfl

theorem parts (p : Program) (f : Frame) (state : State) (name : Name) (offset : Expr) (write : Bool)
    (b : Buffer) (addr : Addr) (accessed : laneAddress p f state name offset write = .ok (b,addr,true)) :
    ∃ layout index, f.buffer name = .ok b ∧ p.layout b.layout = .ok layout ∧ layout.valid = true ∧
      addr = LaneGuard.address b index ∧ LaneGuard.checked b layout index state write = true := by
  unfold laneAddress at accessed
  obtain ⟨candidate,found,rest⟩ := (Simulation.Statements.bind_ok _ _ _).mp accessed
  obtain ⟨layout,layoutFound,rest⟩ := (Simulation.Statements.bind_ok _ _ _).mp rest
  cases valid : layout.valid with
  | false => simp only [valid,Bool.not_false,↓reduceIte,AccessRelocation.failure,Bind.bind,Except.bind] at rest; contradiction
  | true =>
    simp only [valid,Bool.not_true,Bool.false_eq_true,↓reduceIte] at rest
    obtain ⟨value,evaluated,rest⟩ := (Simulation.Statements.bind_ok _ _ _).mp rest
    obtain ⟨index,numeric,result⟩ := (Simulation.Statements.bind_ok _ _ _).mp rest
    have same := Except.ok.inj result
    have sameBuffer := congrArg (fun r : Buffer × Addr × Bool => r.1) same
    dsimp only at sameBuffer
    subst candidate
    exact ⟨layout,index,found,layoutFound,valid,
      (congrArg (fun r : Buffer × Addr × Bool => r.2.1) same).symm,
      congrArg (fun r : Buffer × Addr × Bool => r.2.2) same⟩

theorem read (move : Addr → Addr) (p : Program) (a : EntryInput) (f : Frame) (source target : State)
    (facts : LocalAccess.Facts move p a f source target) (name : Name) (offset : Expr) (b : Buffer) (addr : Addr)
    (accessed : laneAddress p f source name offset false = .ok (b,addr,true)) :
    source.mem.readLE addr 16 = target.mem.readLE (AccessRelocation.moveAddress move b addr) 16 := by
  obtain ⟨layout,index,found,layoutFound,valid,addressEq,accepted⟩ := parts p f source name offset false b addr accessed
  have member := BufferDescriptors.buffer_member f name b found
  have geometric : LaneGuard.geometric b layout index = true := by
    simp only [LaneGuard.checked,Bool.and_eq_true] at accepted
    exact accepted.1
  by_cases role : b.role = .constant
  · obtain ⟨layoutEq,length,nowrap,targetNoWrap,initialized,targetInit,bytes⟩ := facts.pool b member role
    have actualLayout : p.layout b.layout = .ok sourceLayout := by rw [layoutEq]; exact facts.program.2.2.2.2.2.2.2.1
    have sameLayout := Except.ok.inj (layoutFound.symm.trans actualLayout)
    subst layout
    have bound : index+16 ≤ 309 := by
      simp only [LaneGuard.geometric,sourceLayout,Bool.and_eq_true,decide_eq_true_eq,Nat.mul_one] at geometric
      simpa only [length] using geometric.1.1.1
    have original : LaneGuard.address b index = b.base+BitVec.ofNat 64 index := by
      simp [LaneGuard.address,BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [addressEq,original,AccessRelocation.constant_address move b (BitVec.ofNat 64 index) role]
    apply ReadRelocation.read
    intro byte byteBound
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using bytes (index+byte) (by omega)
  · rw [AccessRelocation.moveAddress,if_neg role]
    rw [addressEq]
    exact RegionMemory.read (RegionMemory.Public p a) source target facts.publicBytes _ 16
      (LaneGuard.range p a b layout index (facts.geometry b member) role layoutFound geometric)

#print axioms access
end SClean.LaneAccess
