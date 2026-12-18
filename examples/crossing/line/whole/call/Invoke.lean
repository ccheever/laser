-- @ref LLP 0049.019.007#derive-the-caller-obligations
import Storage
import Legs
namespace Line.Edit.Joint
open ArmBlock ArmBlock.Link Laser.Portable

def sourceCpu (c : Case) (s : State) (base mark : Nat) : Cpu :=
  ⟨s,original c mark,base+32,none⟩

-- The choice is an input to the proof. Quantify over the other
-- channel even when the actual leaf happens to establish both.
inductive Channel where
  | packed
  | cell

def countFrom : Channel → State → Nat → Nat
  | .packed,u,_ => W (X (u.r 8)/4294967296)
  | .cell,_,y => W y

structure Handoff (s : State) (base : Nat) (m : Memory) (n : Nat) (b : Cpu) : Prop where
  line : b.regs.r 0 = 8192
  cap : W (b.regs.r 1) = W (s.r 3)
  used : W (b.regs.r 2) = n
  pos : W (b.regs.r 3) = W (s.r 7)
  out : b.regs.r 4 = 10008
  free : b.regs.result = none
  frame : b.regs.r 29 = s.r 29
  link : b.regs.r 30 = s.r 30
  top : b.sp = base+32
  released : b.saved = none
  mem : b.mem = m

def Supplies (how : Channel) (xs : List CallOp) :=
  ∀ (s : State) (base pc : Nat) (m : Memory), base%16 = 0 →
    ∃ a, enter base pc xs ⟨s,m,base+32,none⟩ = some a ∧
      a.sp%16 = 0 ∧ a.mem = m ∧ a.regs.r 30 = returnPc pc xs ∧
      (∀ c, readyFor c s → readyFor c a.regs) ∧
      ∀ (u : State) (mem : Memory) (y : Nat), u.r 2 = 8192 → u.r 6 = 10000 →
        mem 10004 = some y →
        ∃ b, resume base xs (a.back u mem) = some b ∧
          Handoff s base mem (countFrom how u y) b

macro "supply" : tactic =>
  `(tactic| (
    intro s base pc m aligned
    have top : (base+32)%16 = 0 := by omega
    simp [enter,lead,List.takeWhile,caller,localOp,Link.segment,localStep,guard,top,aligned,Cpu.set,State.set]
    refine ⟨fun c r => ⟨⟨r.1.src,r.1.len,r.1.line,r.1.cap,r.1.used,r.1.limit⟩,r.2.1,r.2.2⟩,?_⟩
    intro u mem y line out cell
    simp [Link.resume,lead,List.takeWhile,List.dropWhile,after,localOp,Link.segment,localStep,Cpu.back,Cpu.set,State.set,
      update,guard,line,out,cell,X]
    constructor <;> simp [countFrom,X,W]))

end Line.Edit.Joint
