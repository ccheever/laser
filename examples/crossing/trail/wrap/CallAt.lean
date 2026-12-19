-- @ref LLP 0049.017.011#following-the-outer-call
import Dispatch
namespace Dispatch
open ArmBlock ArmBlock.Link Laser.Portable Laser.Portable.Compose Laser.Portable.Composed
open Sequence Trail Trail.Feed Trail.Feed.Charge Settle
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

-- A call with arbitrary batch pointers, contents, high halves and
-- scratch registers. Private stack storage is absent from public memory.
structure Request where
  a : Views
  n : Nat
  m : Memory
  base : Nat
  dst : Nat

def Request.cell (r : Request) := r.base+16+16
def Request.env (r : Request) (p : Provider) : Env :=
  ⟨p.binding.writer.origin,r.m,r.cell⟩
def Request.entry (r : Request) (s : State) :=
  s.result = none ∧ ReturnLink s ∧
  s.r 0 = r.a.src ∧ W (s.r 1) = r.a.len ∧ s.r 2 = r.a.ptr ∧
  W (s.r 3) = r.a.cap ∧ W (s.r 4) = r.n ∧ X (s.r 6) = r.dst

def Request.params (r : Request) := [r.a.src,r.a.len,r.a.ptr,r.a.cap,r.n]
def sent (r : Request) (count : Nat) := [r.a.ptr,r.a.cap,count]
def logOf (r : Request) (hot : Bool) (w : Writes) (packet live price : Nat) : List Event :=
  [⟨(Settle.writer hot).name,r.params,w,packet⟩,⟨proc_fare.name,sent r live,[],price⟩]

-- Both the actual wrapper and the actual two inner K bodies must
-- terminate with the given events, without assuming their results.
def sourceAt (r : Request) (flag : Nat) (w : Writes)
    (packet live price : Nat) (budgets : List Nat) :=
  let hot := word flag != 0
  let initial : World := ⟨r.m,budgets,[]⟩
  let final : World := ⟨applyWrites r.m w,[],logOf r hot w packet live price⟩
  (route hot).invoke initial r.params = some (final,[packet,price]) ∧
  root.invoke initial (r.params ++ [flag]) = some (final,[summary price live])

-- In the inner proof the input registers come from the machine path.
-- The portable K caller sends the same five arguments in ABI order.
theorem writerRun (p : Provider) (r : Request) {k : Nat} {w : Writes} {s : State} {packet : Nat}
    (arg : args r.a (r.env p) s) (count : W (s.r 4) = r.n)
    (ok : @Feed.agrees p.binding (@delivery p.binding p.path) (r.env p) s k w packet) :
    run r.m k (initial (fun i => r.params[i]?.getD 0) Quoted.feed.params 0) Quoted.feed.body =
       prependWrites w (.value packet) := by
  have done := ok.2.2.2.2.2.1 0
  have same : p.binding.writer.source = {Quoted.feed with name := p.binding.writer.source.name} := p.feed
  rw [same] at done
  have eq : initial s.r Quoted.feed.params 0 =
      initial (fun i => r.params[i]?.getD 0) Quoted.feed.params 0 := by
    obtain ⟨_,_,src,num,dest,l⟩ := arg
    change word (s.r 1) = _ at num
    change word (s.r 3) = _ at l
    change word (s.r 4) = _ at count
    change initial _ [.view 0,.edit 1,.scalar 2] 0 = initial _ [.view 0,.edit 1,.scalar 2] 0
    simp [Laser.Portable.initial,Request.params,src,dest,← num,← l,← count]
  rw [← eq]
  exact done

theorem readerRun (p : Provider) (r : Request) {w : Writes} {xs : Nat → Nat} {j : Nat}
    (space : Areas r.a) (capacity : r.a.cap ≤ 1048576) (le : j ≤ r.a.cap)
    (reads : Fare.prefixAt (applyWrites r.m w) r.a.ptr j xs) :
    run (applyWrites r.m w) (3*j+5)
        (initial (fun i => (sent r j)[i]?.getD 0) Quoted.fare.params 0) Quoted.fare.body =
      .value (Fare.total xs j) := by
  letI := p.binding
  letI := p.readerOK
  -- The abstract K reader does not consult a result address. Use the
  -- reader's already checked source conclusion, before packet publication.
  let e : Env := ⟨reader.origin,applyWrites r.m w,0⟩
  let s : State := {Sequence.start 0 0 0 with r := fun i => (sent r j)[i]?.getD 0}
  have data : Fare.storage e r.a.ptr r.a.cap j xs := by
    intro _ _; refine ⟨?_,reads⟩
    intro pos; obtain ⟨align,endp⟩ := space.buf (by omega)
    exact ⟨align,by omega⟩
  have h := (Fare.agrees (e:=e) (s:=s) (xs:=xs)
    ⟨rfl,rfl,by simp [e]⟩ rfl ⟨by simp [e],by simp [e],by simp⟩ rfl
    (show W r.a.cap = r.a.cap from Nat.mod_eq_of_lt (by omega))
    (show W j = j from Nat.mod_eq_of_lt (by omega)) data).2.2.1
  rw [show reader.source = Quoted.fare from p.fare,Fare.answer,ite_eq_right (by omega)] at h
  exact h

theorem sourceOk (p : Provider) (r : Request) (flag : Nat) {k i j : Nat} {w : Writes}
    {xs : Nat → Nat} {t : State} (mem : accessible r.a r.m r.n)
    (space : Areas r.a) (size : i ≤ r.a.len) (limit : j ≤ r.a.cap)
    (arg : args r.a (r.env p) t) (count : W (t.r 4) = r.n)
    (ok : @Feed.agrees p.binding (@delivery p.binding p.path) (r.env p) t k w (pack i j))
    (reads : Fare.prefixAt (applyWrites r.m w) r.a.ptr j xs) :
    sourceAt r flag w (pack i j) j (Fare.total xs j) [k,3*j+5] := by
  have cap := mem.2.1
  have len := space.len
  have used := mem.2.2.1
  have a : word r.a.len = r.a.len := Nat.mod_eq_of_lt (by omega)
  have b : word r.a.cap = r.a.cap := Nat.mod_eq_of_lt (by omega)
  have c : word r.n = r.n := Nat.mod_eq_of_lt (by omega)
  obtain ⟨low,_,wide⟩ := unpack i j (by omega) (by omega)
  have narrow : Fare.total xs j < 4294967296 := by have := Fare.bounded xs j; omega
  let hot := word flag != 0
  let y := Fare.total xs j
  let events : List Event := [⟨(Settle.writer hot).name,r.params,w,pack i j⟩]
  let v : World := ⟨applyWrites r.m w,[],logOf r hot w (pack i j) j y⟩
  have inner : (route hot).invoke ⟨r.m,[k,3*j+5],[]⟩ r.params = some (v,[pack i j,y]) := by
    apply inputs (t:=⟨applyWrites r.m w,[3*j+5],events⟩)
    · rw [a,b,c]
      have runWriter := writerRun p r arg count ok
      unfold events
      cases hot
      · exact leafCall source_feed _ _ _ [] r.params rfl _ _ (decide_eq_true wide) runWriter
      · exact leafCall source_refill _ _ _ [] r.params rfl _ _ (decide_eq_true wide) runWriter
    · rw [b,low]
      exact leafCall source_fare _ _ [] events (sent r j) rfl [] y
        (decide_eq_true narrow) (readerRun p r space cap limit reads)
  refine ⟨inner,?_⟩
  have full := chooses hot (src:=r.a.src) (ptr:=r.a.ptr) (xs:=r.a.len) (cap:=r.a.cap)
    (n:=r.n) (w:=⟨r.m,[k,3*j+5],[]⟩) (v:=v) (x:=pack i j) (y:=y) flag rfl
    (by rw [a,b,c];exact inner)
  rw [low] at full
  exact full

end Dispatch
