-- @ref LLP 0049.017.011#following-the-outer-call
import Outer
import Use
namespace Dispatch
open ArmBlock ArmBlock.Link Laser.Portable Outer Sequence Settle
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

-- The same continuation serves both branches. A provider proof is
-- supplied later, independently of its address or writer convention.
def program (plain cached : Nat) : List Insn :=
  [.frame (.push 48),.frame .frame,.spill false 6 32,.core (.act (.copy 7 5)),
   .address 5 16,.core (.zero 7 8),.call cached,.core (.jump 9),.call plain,
   .read 8 16,.read 9 24,.spill true 6 32,.core (.act (.orShift 8 8 9 32)),
   .core (.output64 8 6 (.plus 0)),.frame (.pop 48),.core .ret]

def bounds (origin base dst : Nat) : Bounds := ⟨origin,base+16,32,dst⟩
def startAt (base : Nat) (s : State) (m : Memory) : Cpu := ⟨s,m,base+16+48,none⟩
def held (s : State) : Saved :=
  ⟨48,s.r 29,s.r 30,update (fun _ => none) 32 (X (s.r 6))⟩
def index (cached : Bool) := if cached then 7 else 9
def atCall (s : State) (m : Memory) (origin base : Nat) (cached : Bool) : Cpu :=
  let t := ((s.set 29 (base+16)).set 7 (W (s.r 5))).set 5 (X (base+16+16))
  ⟨t.set 30 (origin+4*index cached),m,base+16,some (held s)⟩

theorem enter (s : State) (m : Memory) (origin base dst plain cached : Nat)
    (align : base%16 = 0) :
    let hot := word (s.r 5) != 0
    drive (bounds origin base dst) (program plain cached) 7 0 (startAt base s m) =
      some (.invoke (if hot then cached else plain) (index hot) (atCall s m origin base hot)) := by
  have top : (base+16+48)%16 = 0 := by omega
  have low : W (W (s.r 5)) = word (s.r 5) := Nat.mod_mod _ _
  by_cases z : word (s.r 5) = 0 <;>
    simp [bounds,program,startAt,drive,one,localStep,Cpu.set,guard,ArmBlock.next,exec,
          State.low,State.set,top,atCall,held,index,low,z]

def answerAt (s u : State) (n price : Nat) :=
  let t := ((u.set 8 (W n)).set 9 (W price)).set 6 (X (s.r 6))
  let y := X (W n ||| (W price <<< 32))
  let t := {(t.set 8 y) with result := some (X y)}
  (t.set 29 (s.r 29)).set 30 (s.r 30)

def outMem (m : Memory) (dst x : Nat) := (Wide.publish ⟨0,m,dst⟩ x).read

theorem resume (s : State) (u : Cpu) (origin base dst plain cached live price : Nat)
    (hot : Bool) (d : X (s.r 6) = dst) (ok : u.regs.result = none)
    (sp : u.sp = base+16)
    (lo : u.mem (base+16+16) = some live)
    (hi : u.mem (base+16+24) = some price) :
    let y := X (X (W live ||| (W price <<< 32)))
    drive (bounds origin base dst) (program plain cached) (if hot then 8 else 7)
        (index hot) {u with saved := some (held s)} =
      some (.back ⟨answerAt s u.regs live price, outMem u.mem dst y,base+16+48,none⟩) := by
  have xd : X dst = dst := by rw [← d]; exact Nat.mod_mod _ _
  cases hot <;>
    simp [bounds,program,drive,one,localStep,Cpu.set,guard,ArmBlock.next,exec,
      Addr.get,State.set,held,index,sp,lo,hi,ok,d,xd,answerAt,update,outMem,
      Wide.publish,Edit.replay]

theorem clear {base area entries pc ops s q u log}
    (run : Goes base area entries pc ops s q u log) : u.regs.result = none := by
  induction run with
  | localOps _ _ ih => exact ih
  | invoke _ _ _ _ _ _ ih => exact ih
  | tail _ _ h => cases h <;> rfl

theorem encoding {live price : Nat} (lo : live < 4294967296) (hi : price < 4294967296) :
    X (X (W live ||| (W price <<< 32))) = summary price live := by
  have a : word live = live := Nat.mod_eq_of_lt lo
  have b : longWord (price*4294967296) = price*4294967296 := Nat.mod_eq_of_lt (by omega)
  have fit := packedFits live price
  rw [a,b] at fit
  rw [show W live = live from a,show W price = price from Nat.mod_eq_of_lt hi,
      Nat.shiftLeft_eq,Nat.or_comm,summary,b]
  exact (congrArg X (Nat.mod_eq_of_lt fit)).trans (Nat.mod_eq_of_lt fit)

end Dispatch
