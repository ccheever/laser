import Blocks.Claims
import Blocks.Sums
/-!
# The checker

It runs the block and `k` turns of the plain body, each from the same unknown state, and gets a formula for every variable, every
element of memory and the way out. Then it asks for each of them whether the two can differ. A solver answers that outside of this program
and writes down why not. Here that is only read again, by the checker in Lean's library. `Sound.lean` proves that a yes can be believed.
-/
namespace Blocks
open Std.Tactic.BVDecide

variable {Γ : Sig}

/-! ## What is unknown: `i`, the lengths, the variables, the elements at a fixed distance from `i`, and whether so many elements from `i`
on are there. That last one is a bit of its own, because solvers are slow at comparing sums. And what registers hold, for `Kept.lean`. Each
has a number. -/

def turnAtom : Nat := 0
def lenAtom (p : Nat) : Nat := 5 * p + 1
def varAtom (x : Nat) : Nat := 5 * x + 2
def memAtom (p c : Nat) : Nat := 5 * (2 ^ p * (2 * c + 1))
def fitAtom (p c : Nat) : Nat := 5 * (2 ^ p * (2 * c + 1)) + 3
def regAtom (x l : Nat) : Nat := 5 * (16 * x + l) + 4

/-- A state as formulas over these. What isn't in a list is as it was at the start. -/
structure Sy (Γ : Sig) where
  var : List ((x : Nat) × V (Γ.var x)) := []
  mem : List ((p : Nat) × Nat × V (Γ.mem p)) := []
  tmp : List ((x : Nat) × Array (V (Γ.tmp x))) := []
  go : V 1 := .const 1
  ret : V 1 := .const 0
  value : V Γ.ret := .const 0

def lookVar : List ((x : Nat) × V (Γ.var x)) → (x : Nat) → V (Γ.var x)
  | [], x => .var (varAtom x)
  | ⟨y, v⟩ :: r, x => if h : y = x then h ▸ v else lookVar r x

def lookMem : List ((p : Nat) × Nat × V (Γ.mem p)) → (p c : Nat) → V (Γ.mem p)
  | [], p, c => .var (memAtom p c)
  | ⟨q, d, v⟩ :: r, p, c => if h : q = p then (if d = c then h ▸ v else lookMem r p c) else lookMem r p c

def lookTmp : List ((x : Nat) × Array (V (Γ.tmp x))) → (x l : Nat) → V (Γ.tmp x)
  | [], _, _ => .const 0
  | ⟨y, v⟩ :: r, x, l => if h : y = x then h ▸ v.getD l (.const 0) else lookTmp r x l

/-- An expression in each lane, in turn `i + j`. -/
def Ex.sym (j : Nat) (s : Sy Γ) : Ex Γ w → Nat → V w
  | .lit v, _ => .const v
  | .var x, _ => lookVar s.var x
  | .tmp x, l => lookTmp s.tmp x l
  | .turn, _ => .add (.var turnAtom) (.const (BitVec.ofNat 64 j))
  | .len p, _ => .var (lenAtom p)
  | .bin o a b, l => .op o (a.sym j s l) (b.sym j s l)
  | .eq a b, l => .same (a.sym j s l) (b.sym j s l)
  | .lt a b, l => .lt (a.sym j s l) (b.sym j s l)
  | .pick c a b, l => .choose (c.sym j s l) (a.sym j s l) (b.sym j s l)
  | .cut k v a, l => .cut k v (a.sym j s l)
  | .join a, l => .cat (a.sym j s (2 * l + 1)) (a.sym j s (2 * l))
  | .half v a, l => .cut (l % 2 * v) v (a.sym j s (l / 2))
  | .cat a b, l => .cat (a.sym j s l) (b.sym j s l)
  | .mix n m a b, l => if m.getD l 0 < n then a.sym j s (m.getD l 0) else b.sym j s (m.getD l 0 - n)
  | .any n a, _ => .anyOf (a.sym j s) n
  | .sum n a, _ => .sumOf (a.sym j s) n
  | .first n v a, _ => .firstOf v (a.sym j s) n 0

/-- `i + c ≤ len p` -/
def fits (p c : Nat) : V 1 := .var (fitAtom p c)

/-- Steps go on being worked out after one that stops or returns, but then nothing in them counts. With `calm` it is known that nothing
stopped or returned. Then no check is in the way of what is asked about the values. -/
def Step.sym (calm : Bool) (j : Nat) (s : Sy Γ) : Step Γ → Sy Γ
  | .tmp x n e => { s with tmp := ⟨x, Array.ofFn fun l : Fin n => e.sym j s l⟩ :: s.tmp }
  | .load on _ x n p off h =>
    let c := on.sym j s 0
    { s with
      go := if calm then s.go else .both s.go (.either (.no c) (fits p (j + off + n)))
      tmp := ⟨x, Array.ofFn fun l : Fin n => .choose c (h ▸ lookMem s.mem p (j + off + l)) (.const 0)⟩ :: s.tmp }
  | .need on _ c => if calm then s else { s with go := .both s.go (.either (.no (on.sym j s 0)) (c.sym j s 0)) }
  | .set on x e => { s with var := ⟨x, .choose (.both s.go (on.sym j s 0)) (e.sym j s 0) (lookVar s.var x)⟩ :: s.var }
  | .store on _ p n off e =>
    let c := on.sym j s 0
    let go := if calm then s.go else .both s.go (.either (.no c) (fits p (j + off + n)))
    let new := (Array.ofFn fun l : Fin n =>
      (⟨p, j + off + l, .choose (.both go c) (e.sym j s l) (lookMem s.mem p (j + off + l))⟩ : (p : Nat) × Nat × V (Γ.mem p))).toList
    { s with go, mem := new ++ s.mem }
  | .ret on e =>
    if calm then s else
      let c := .both s.go (on.sym j s 0)
      { s with go := .both s.go (.no c), ret := .either s.ret c, value := .choose c (e.sym j s 0) s.value }

def symSteps (calm : Bool) (j : Nat) (b : List (Step Γ)) (s : Sy Γ) : Sy Γ := b.foldl (Step.sym calm j) { s with tmp := [] }

/-- The states before each of `n` turns and after the last one. -/
def symTurns (calm : Bool) (body : List (Step Γ)) : (n j : Nat) → Sy Γ → List (Sy Γ) × Sy Γ
  | 0, _, s => ([], s)
  | n + 1, j, s => let (l, e) := symTurns calm body n (j + 1) (symSteps calm j body s); (s :: l, e)

/-! ## The questions. Each formula has to be false whatever is put in for what is unknown. -/

/-- If `i + c ≤ len p`, then also with a smaller `c`. Said for neighbours in a list of the `c` that occur. -/
def fewer (p : Nat) : List Nat → List Q
  | c :: d :: r => (if c ≤ d then .gate .or (.not (Q.is (fits p d))) (Q.is (fits p c)) else .const true) :: fewer p (d :: r)
  | _ => []

/-- Up to where the steps look at each piece, in turns `i` to `i + n - 1`. -/
def reach (n : Nat) (b : List (Step Γ)) : List (Nat × Nat) :=
  (b.filterMap fun | .load _ _ _ m p off _ => some (p, off + m) | .store _ _ p m off _ => some (p, off + m) | _ => none).flatMap
    fun (p, c) => (List.range n).map fun j => (p, j + c)

def room (k : Nat) (block body : List (Step Γ)) : Q :=
  let all := reach 1 block ++ reach k body
  .all ((all.map (·.1)).eraseDups.flatMap fun p => fewer p ((all.filter (·.1 = p)).map (·.2)).eraseDups.mergeSort)

/-- A question, and what is known when it is asked. A certificate may do without the second. -/
structure Ask where
  known : Q
  wrong : Q

/-- What a run may have changed. -/
def vars (l : List ((x : Nat) × V (Γ.var x))) : List Nat := (l.map (·.1)).eraseDups
def cells (l : List ((p : Nat) × Nat × V (Γ.mem p))) : List (Nat × Nat) := (l.map fun m => (m.1, m.2.1)).eraseDups

def questions (k : Nat) (block body : List (Step Γ)) : List Ask :=
  let b := symSteps false 0 block ({} : Sy Γ)
  let room := room k block body
  let done : V 1 := .or b.go b.ret
  let ask (c : V 1) (q : Q) : Ask := ⟨Q.and room (Q.is c), q⟩
  -- The block goes to its end. Then so does each of these turns, if those before it did, and what they leave behind is the same.
  let bc := symSteps true 0 block ({} : Sy Γ)
  let (before, pc) := symTurns true body k 0 ({} : Sy Γ)
  let turns := before.zipIdx.map fun (s, j) => ask b.go (.not (Q.is (symSteps false j body s).go))
  let same := (vars (bc.var ++ pc.var)).map (fun x => ask b.go (.differ (lookVar pc.var x) (lookVar bc.var x)))
    ++ (cells (bc.mem ++ pc.mem)).flatMap (fun (q, c) => (Q.bytes (lookMem pc.mem q c) (lookMem bc.mem q c)).map (ask b.go))
  -- The block returns something. Then so does one of these turns, and the memory is the same.
  let ret := if b.ret = .const 0 then [] else
    let p := (symTurns false body k 0 ({} : Sy Γ)).2
    [ask b.ret (.not (Q.is p.ret)), ask b.ret (.differ p.value b.value)]
      ++ (cells (b.mem ++ p.mem)).map fun (q, c) => ask b.ret (.differ (lookMem p.mem q c) (lookMem b.mem q c))
  -- It gives up. Then nothing has changed.
  let up := (vars b.var).map (fun x => ask (.not done) (.differ (lookVar b.var x) (.var (varAtom x))))
    ++ (cells b.mem).map (fun (q, c) => ask (.not done) (.differ (lookMem b.mem q c) (.var (memAtom q c))))
  turns ++ same ++ ret ++ up

def fresh (q : Q) : Known := if small q then learnQ q {} else {}

/-- What `Sums.lean` learns from it, which is mostly the same as for the question before. -/
def learned (was : Option (Q × Known)) (q : Q) : Known := match was with
  | some (q', k) => if q' = q then k else fresh q
  | none => fresh q

/-- Each question, and whether it needs no solver. -/
def settle : Option (Q × Known) → List Ask → List (Ask × Bool)
  | _, [] => []
  | was, a :: r =>
    let k := learned was a.known
    (a, small a.wrong && easy k a.wrong) :: settle (some (a.known, k)) r

/-- One certificate for each other question. One that begins with `alone` is for the question without what is known. -/
def Ask.judge (a : Ask) (cert : String) : Bool :=
  if cert.startsWith "alone" then Reflect.verifyBVExpr a.wrong (cert.drop 5).toString
  else Reflect.verifyBVExpr (Q.and a.known a.wrong) cert

def judgeAll (qs : List Ask) (certs : List String) : Bool :=
  qs.length == certs.length && (((settle none qs).zip certs).map fun ((q, sure), c) => Task.spawn fun _ => sure || q.judge c).all Task.get

def verdict {Γ : Sig} (k : Nat) (block body : List (Step Γ)) (certs : List String) : Bool := judgeAll (questions k block body) certs

/-- A loop with this body writes nothing and carries nothing, so its last block may start early. -/
def still {Γ : Sig} (body : List (Step Γ)) : Bool := body.all fun | .set .. | .store .. => false | _ => true

/-- For each part of the loop, from the largest on: the checker says yes, or it is the compiler's own. **This is what has to be true before
the C is printed.** Claim 5 is about it. -/
def Loop.ok (l : Loop Γ) (certs : List (List String)) : Bool :=
  l.parts.length == certs.length
    && (l.parts.zip certs).all (fun (p, c) => match p with | (k, some b) => verdict k b l.body c | (_, none) => takes l.body)
    && (!l.early || still l.body)

end Blocks
