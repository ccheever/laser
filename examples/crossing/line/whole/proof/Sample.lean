-- @ref LLP 0049.019.005#first-eligible-visit
import Wide
namespace Line.Visit
open ArmBlock Laser.Portable

structure Sample where
  used : Nat
  cap : Nat
  scale : Nat
  limit : Nat
  overflow : Bool

def exactFit : Sample := ⟨0,48,1,1176,false⟩
def large : Sample := ⟨0,48,0x234567,0xa206d128,false⟩
def retry : Sample := ⟨2,52,1,1176,true⟩
def invalid : Sample := ⟨2,1,1,1176,false⟩

def Sample.memory (c : Sample) (p : Nat) : Option Nat :=
  if p % 4 ≠ 0 then none
  else if 4096 ≤ p ∧ p < 4288 then
    some (if c.overflow && p == 4284 then 4294967295 else c.scale * ((p-4096)/4+1))
  else if 8192 ≤ p ∧ p < 8192+4*c.cap then
    some (if c.used = 0 then 7777 else if p = 8192 then 3 else if p = 8196 then 7 else 7777)
  else if p = 10000 then some 777 else if p = 10004 then some 888 else none
def Sample.env (c : Sample) : Env := ⟨64,c.memory,10000⟩
def Sample.args (c : Sample) : State :=
  ⟨fun i => [4096,48,8192,c.cap,c.used,c.limit,10000][i]?.getD 32768,
   fun _ => ⟨1,2,3,4⟩,⟨true,true⟩,none⟩
def Sample.total (c : Sample) (n : Nat) :=
  (if c.used = 2 then 7 else 0) + c.scale * (n*(n+1)/2)
def Sample.records (c : Sample) (n : Nat) : Writes :=
  (List.range n).map fun i => (8192+4*(c.used+i),c.total (i+1))

def pack (n x : Nat) := n*4294967296+x
def published (c : Sample) (accepted count width : Nat) :=
  Wide.publish (Edit.replay c.env (c.records accepted)) (pack count width)

end Line.Visit
