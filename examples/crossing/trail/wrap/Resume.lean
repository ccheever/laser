-- @ref LLP 0049.017.011#following-the-outer-call
import Window
namespace Dispatch
open ArmBlock ArmBlock.Link Laser.Portable Outer Sequence Trail Trail.Feed Trail.Feed.Charge Settle
set_option maxHeartbeats 4000000
set_option maxRecDepth 8192

def hot (s : State) := word (s.r 5) != 0
def arrival (r : Request) (s : State) (origin : Nat) :=
  (atCall s r.m origin r.base (hot s)).regs

theorem receive {r : Request} {origin p s} (place : Placed r p origin) (e : r.entry s) :
    args r.a (r.env p) (arrival r s origin) ∧ W ((arrival r s origin).r 4) = r.n ∧
    ReturnLink (arrival r s origin) := by
  have fit := place.fit
  have align := place.text.1
  have hi := place.text.2
  have ptr : X (r.base+16+16) = r.cell := Nat.mod_eq_of_lt (by omega)
  obtain ⟨none,_,src,num,dst,cap,n,_⟩ := e
  refine ⟨⟨none,ptr,src,num,dst,cap⟩,n,?_⟩
  change (origin+4*index (hot s))%4 = 0 ∧ origin+4*index (hot s) < _
  unfold index; split <;> omega

def complete (r : Request) (p : Provider) (s : State) (origin left right : Nat)
    (w : Writes) (live price : Nat) (t : Cpu) :=
  Outer.Runs (bounds origin r.base r.dst) (program left right) r.area 0 (startAt r.base s r.m)
    t [⟨p.binding.caller,p.binding.entries,r.base,[w,[]]⟩] ∧
  t.sp = r.base+64 ∧ t.saved = none ∧ t.regs.r 29 = s.r 29 ∧ t.regs.r 30 = s.r 30 ∧
  t.regs.r 0 = 0 ∧ scratch.kept s t.regs ∧ t.regs.result = some (summary price live) ∧
  release r t.mem = outMem (applyWrites r.m w) r.dst (summary price live) ∧
  Wide.inside r.a.ptr r.a.cap w = true

theorem returnPath {r : Request} {origin left right p s w live price u}
    (place : Placed r p origin) (e : r.entry s)
    (target : (if hot s then right else left) = p.binding.caller.origin)
    (call : inner p r (arrival r s origin) u w) (got : Returned r w live price u) :
    ∃ t, complete r p s origin left right w live price t ∧
      ∀ j, j < r.a.cap → release r t.mem (r.a.ptr+4*j) = u.mem (r.a.ptr+4*j) := by
  have record := call
  obtain ⟨_,_,_,_,path,sp,_,_,lr,status,_,keep⟩ := call
  have clean := clear path
  have pre := enter s r.m origin r.base r.dst left right place.aligned
  change _ = some (Stop.invoke (if hot s then right else left) _ _) at pre
  rw [target] at pre
  have endp := resume s u origin r.base r.dst left right live price (hot s)
    e.2.2.2.2.2.2.2 clean sp got.low got.high
  have eq := encoding got.words.1 got.words.2
  dsimp only at endp
  rw [eq] at endp
  let t : Cpu := ⟨answerAt s u.regs live price, outMem u.mem r.dst (summary price live),
      r.base+16+48,none⟩
  have done : Outer.Runs (bounds origin r.base r.dst) (program left right) r.area 0
      (startAt r.base s r.m) t [⟨p.binding.caller,p.binding.entries,r.base,[w,[]]⟩] := by
    exact .call pre record lr (.ret endp)
  have keeps : scratch.kept s t.regs := by
    refine ⟨fun j no => ?_,fun j no => keep.2.1 j no,by simp [scratch]⟩
    have kept := keep.1 j no
    simp [scratch] at no
    have a : j ≠ 5 := by omega
    have b : j ≠ 6 := by omega
    have c : j ≠ 7 := by omega
    have d : j ≠ 8 := by omega
    have f : j ≠ 9 := by omega
    simpa [t,answerAt,arrival,atCall,State.set,a,b,c,d,f,no] using kept
  refine ⟨t,⟨done,rfl,rfl,rfl,rfl,status,keeps,congrArg some eq,
    expose place got _,got.inside⟩,?_⟩
  intro j h
  obtain ⟨frame,out⟩ := place.loan
  unfold apart at frame out
  rw [release,ite_eq_left (by omega)]
  exact Wide.untouched ⟨0,u.mem,r.dst⟩ (summary price live) (r.a.ptr+4*j)
    (by dsimp; omega)

theorem visit {r : Request} {origin left right p s}
    (place : Placed r p origin) (e : r.entry s) (input : accessible r.a r.m r.n)
    (target : (if hot s then right else left) = p.binding.caller.origin) :
    ∃ t i j w k price,
      complete r p s origin left right w j price t ∧
      sourceAt r (s.r 5) w (pack i j) j price [k,3*j+5] ∧
      Ready r.a.cap j (release r t.mem) r.a.ptr := by
  obtain ⟨arg,n,link⟩ := receive place e
  obtain ⟨u,i,j,w,k,price,call,got,source,again⟩ :=
    runInner p r origin (s.r 5) _ place input arg n link
  obtain ⟨t,done,cell⟩ := returnPath place e target call got
  obtain ⟨cap,live,reads⟩ := again.2.1
  refine ⟨t,i,j,w,k,price,done,source,cap,live,?_⟩
  intro k less
  rw [cell k (by omega)]
  exact reads k less

end Dispatch
