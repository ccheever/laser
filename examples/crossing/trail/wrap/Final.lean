-- @ref LLP 0049.017.011#following-the-outer-call
import ImageData
import Failure
namespace Native
open ArmBlock ArmBlock.Link Laser.Portable Sequence Settle Dispatch
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000

def left := Elm.provider.binding.caller.origin
def right := Fir.provider.binding.caller.origin

def apartFrom (b : Outer.Body) (p : Provider) :=
  let c := p.binding.caller
  let sep := fun x i n => Trial.apart b.origin b.offset (4*b.words.length) x i n
  sep c.origin c.offset c.bytes &&
    p.binding.entries.all fun a => sep a.origin a.offset a.bytes

def conforms (b : Outer.Body) : Bool :=
  digest == Elm.Laser.Portable.imageBlake3 && Trial.same &&
  b.symbol == spelling "_elm_" ++ Laser.Portable.Composed.root.name &&
  b.origin%16 == 0 && b.offset%4 == 0 && b.origin+4*b.words.length < 18446744073709551616 &&
  apartFrom b Elm.provider && apartFrom b Fir.provider &&
  b.decoded == some (program left right)

-- Check all words with the Lean decoder, including both actual BL
-- destinations relative to the address of the instruction itself.
theorem resolved : conforms body = true ∧ body.decoded = some (program left right) ∧
    Elm.Trail.reader = Fir.Trail.reader := by
  exact ⟨by decide +kernel,by decide +kernel,Trial.bound.2.1⟩

def selected (s : State) := Settle.provider (s.r 5)
theorem target (s : State) :
    (if Dispatch.hot s then right else left) = (selected s).binding.caller.origin := by
  unfold selected Settle.provider Dispatch.hot
  cases (word (s.r 5) != 0) <;> rfl

def room (r : Request) :=
  Placed r Elm.provider body.origin ∧ Placed r Fir.provider body.origin

theorem ready (r : Request) (s : State) (ok : room r) :
    Placed r (selected s) body.origin := by
  unfold selected Settle.provider
  split
  · exact ok.2
  · exact ok.1

theorem execution {r : Request} {s : State} (space : room r) (entry : r.entry s)
    (input : Trail.Feed.accessible r.a r.m r.n) :
    conforms body = true ∧ body.decoded = some (program left right) ∧
    matchesProvider (Dispatch.hot s) (selected s) ∧
    ∃ t i j w k price,
      complete r (selected s) s body.origin left right w j price t ∧
      sourceAt r (s.r 5) w (Trail.pack i j) j price [k,3*j+5] ∧
      Trail.Ready r.a.cap j (release r t.mem) r.a.ptr :=
  ⟨resolved.1,resolved.2.1,Settle.selected _,visit (ready r s space) entry input (target s)⟩

theorem rejection {r : Request} {s : State} (space : room r) (entry : r.entry s)
    (bad : r.a.cap > 1048576 ∨ r.n > r.a.cap) :
    conforms body = true ∧ body.decoded = some (program left right) ∧
    matchesProvider (Dispatch.hot s) (selected s) ∧
    (∃ t, complete r (selected s) s body.origin left right [] bad32 bad32 t) ∧
    sourceAt r (s.r 5) [] bad64 bad32 bad32 [2,3*bad32+5] :=
  ⟨resolved.1,resolved.2.1,Settle.selected _,refuse (ready r s space) entry bad (target s)⟩

#print axioms resolved
#print axioms execution
#print axioms rejection
end Native
