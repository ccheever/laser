-- @ref LLP 0049.017.011#following-the-outer-call
import Resume
namespace Dispatch
open ArmBlock ArmBlock.Link Laser.Portable Laser.Portable.Compose Laser.Portable.Composed
open Sequence Trail Trail.Feed Trail.Feed.Charge Settle
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

def bad32 := 4294967295
def bad64 := 18446744073709551615

theorem rejectSource {r : Request} {origin p s} (place : Placed r p origin)
    (entry : r.entry s) (bad : r.a.cap > 1048576 ∨ r.n > r.a.cap)
    (slot : @Slot p.binding (r.env p))
    (text : @offCode p.binding (r.cell+8) 4) :
    sourceAt r (s.r 5) [] bad64 bad32 bad32 [2,3*bad32+5] := by
  letI := p.binding
  letI := p.sites
  letI := p.path
  letI := p.readerOK
  obtain ⟨arg,n,_⟩ := receive place entry
  have stop := (feedInvalid delivery arg n slot bad).1
  have runWriter := writerRun p r arg n stop
  have a : word r.a.len = r.a.len := by rw [← entry.2.2.2.1]; exact Nat.mod_mod _ _
  have b : word r.a.cap = r.a.cap := by rw [← entry.2.2.2.2.2.1]; exact Nat.mod_mod _ _
  have c : word r.n = r.n := by rw [← entry.2.2.2.2.2.2.1]; exact Nat.mod_mod _ _
  let e : Env := ⟨reader.origin,r.m,r.cell+8⟩
  let t : State := {s with r := fun i => ((sent r bad32) ++ [e.output])[i]?.getD 0}
  have align := place.aligned
  have fit := place.fit
  have aligned : e.output%4 = 0 := by simp only [e,Request.cell];omega
  have last : e.output+4 ≤ 18446744073709551616 := by simp only [e,Request.cell];omega
  have wrong : r.a.cap > 1048576 ∨ bad32 > r.a.cap := by unfold bad32;omega
  have runReader := (fareInvalid (p:=r.a.ptr) (e:=e) (s:=t)
    ⟨entry.1,rfl,last⟩ rfl ⟨aligned,last,by simp⟩ text rfl b (show W bad32 = bad32 by rfl) wrong).2.2.1
  rw [show reader.source = Quoted.fare from p.fare] at runReader
  let h := hot s
  let events : List Event := [⟨(Settle.writer h).name,r.params,[],bad64⟩]
  let v : World := ⟨r.m,[],logOf r h [] bad64 bad32 bad32⟩
  have routeBad : (route h).invoke ⟨r.m,[2,3*bad32+5],[]⟩ r.params =
      some (v,[bad64,bad32]) := by
    apply inputs (t:=⟨r.m,[3*bad32+5],events⟩)
    · rw [a,b,c]
      unfold events
      cases h
      · exact leafCall source_feed _ 2 _ [] r.params rfl [] bad64 rfl runWriter
      · exact leafCall source_refill _ 2 _ [] r.params rfl [] bad64 rfl runWriter
    · rw [b]
      exact leafCall source_fare r.m (3*bad32+5) [] events (sent r bad32) rfl [] bad32 rfl runReader
  refine ⟨routeBad,?_⟩
  exact chooses h (src:=r.a.src) (ptr:=r.a.ptr) (xs:=r.a.len) (cap:=r.a.cap)
    (n:=r.n) (w:=⟨r.m,[2,3*bad32+5],[]⟩) (v:=v) (x:=bad64) (y:=bad32)
    (s.r 5) rfl (by rw [a,b,c];exact routeBad)

-- The capacity and count guards precede all loads. No initialized
-- input or readable trail prefix is assumed for this case.
theorem refuse {r : Request} {origin left right p s}
    (place : Placed r p origin) (e : r.entry s)
    (bad : r.a.cap > 1048576 ∨ r.n > r.a.cap)
    (target : (if hot s then right else left) = p.binding.caller.origin) :
    (∃ t, complete r p s origin left right [] bad32 bad32 t) ∧
    sourceAt r (s.r 5) [] bad64 bad32 bad32 [2,3*bad32+5] := by
  letI := p.binding
  letI := p.sites
  letI := p.readerOK
  letI := p.path
  have fit := place.fit
  have align := place.aligned
  have off (q n : Nat) (lo : r.base ≤ q) (hi : q+n ≤ r.base+64) : offCode q n := by
    have x := place.stackCode.1.2 writer Sites.calls.2.2.1
    have y := place.stackCode.1.2 reader Sites.calls.2.2.2.1
    unfold apart at x y
    exact ⟨by omega,by omega⟩
  have slot : Slot (r.env p) := by
    refine ⟨rfl,?_,?_,off _ _ ?_ ?_⟩
    all_goals simp only [Request.env,Request.cell];omega
  have text : offCode (r.cell+8) 4 := off _ _ (by unfold Request.cell;omega) (by unfold Request.cell;omega)
  have slots : r.area r.cell ∧ r.area (r.cell+4) ∧ r.area (r.cell+8) := by simp [Request.area]
  obtain ⟨arg,n,link⟩ := receive place e
  obtain ⟨u,exec,lo,_,price,unchanged⟩ := rejected arg n link align place.ptr
    (by simp only [Request.env,Request.cell];omega) slot text bad place.separate
    (fun _ _ h => .inl ⟨_,h⟩) slots
  have got : Returned r [] bad32 bad32 u := by
    refine ⟨lo,price,by unfold bad32;decide,rfl,?_⟩
    intro q outside
    apply unchanged
    all_goals simp only [Request.env,Request.cell];omega
  obtain ⟨t,done,_⟩ := returnPath place e target exec got
  exact ⟨⟨t,done⟩,rejectSource place e bad slot text⟩

end Dispatch
