-- @ref LLP 0049.019.007#derive-the-caller-obligations
import Storage
import Carry
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable

def sourceCpu (c : Case) (s : State) (base mark bytes : Nat) : Cpu :=
  ⟨s,original c mark,base+bytes,none⟩

-- The choice is an input to the proof. Quantify over the other
-- channel even when the actual leaf happens to establish both.
inductive Channel where
  | packed
  | cell

def countFrom : Channel → State → Nat → Nat
  | .packed,u,_ => W (X (u.r 8)/4294967296)
  | .cell,_,y => W y

structure Handoff (s : State) (base bytes : Nat) (m : Memory) (n : Nat) (b : Cpu) : Prop where
  line : b.regs.r 0 = s.r 2
  cap : W (b.regs.r 1) = W (s.r 3)
  used : W (b.regs.r 2) = n
  pos : W (b.regs.r 3) = W (s.r 7)
  out : b.regs.r 4 = s.r 6 + 8
  free : b.regs.result = none
  frame : b.regs.r 29 = s.r 29
  link : b.regs.r 30 = s.r 30
  top : b.sp = base+bytes
  released : b.saved = none
  mem : b.mem = m

-- @ref LLP 0049.019.007#carry-words-in-preserved-registers
-- The only pointer arithmetic here is on the result region. Full
-- data and stack authority are required separately by Run.
def Supplies (how : Channel) (xs : List CallOp) (bytes : Nat) :=
  ∀ (s : State) (base pc : Nat) (m : Memory), base%16 = 0 →
    s.r 2 < 18446744073709551616 → s.r 6%8 = 0 → s.r 6+16 ≤ 18446744073709551616 →
    ∃ a, enter base pc xs ⟨s,m,base+bytes,none⟩ = some a ∧
      a.sp%16 = 0 ∧ a.mem = m ∧ a.regs.r 30 = returnPc pc xs ∧
      (∀ c, readyFor c s → readyFor c a.regs) ∧
      ∀ (u : State) (mem : Memory) (y : Nat), mem (s.r 6+4) = some y →
        ∃ b, resume base xs (a.back (writer.frame.bank a.regs u) mem) = some b ∧
          Handoff s base bytes mem (countFrom how u y) b

macro "supply" : tactic =>
  `(tactic| (
    intro s base pc m aligned line slot bound
    have address : X (s.r 6+4) = s.r 6+4 := Nat.mod_eq_of_lt (by omega)
    have rank : X (s.r 6+8) = s.r 6+8 := Nat.mod_eq_of_lt (by omega)
    have cellAligned : (s.r 6+4)%4 = 0 := by omega
    have basePtr : X (s.r 2) = s.r 2 := Nat.mod_eq_of_lt line
    have role : writer = peer0 := by rfl
    simp [enter,lead,List.takeWhile,caller,localOp,Link.segment,localStep,guard,aligned,
      Nat.add_mod,Cpu.set,State.set]
    refine ⟨fun c r => ⟨⟨r.1.src,r.1.len,r.1.line,r.1.cap,r.1.used,r.1.limit⟩,r.2.1,r.2.2⟩,?_⟩
    intro u mem y cell
    simp [Link.resume,lead,List.takeWhile,List.dropWhile,after,localOp,Link.segment,localStep,
      Cpu.back,Cpu.set,State.set,update,guard,role,LinkedEntry.frame,peer0,Frame.bank,
      address,rank,cellAligned,basePtr,cell]
    constructor <;> simp [countFrom,wordX,W,X]))

end Line.Edit.Joint
