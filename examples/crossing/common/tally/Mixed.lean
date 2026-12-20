-- @ref LLP 0049.017.014#chunk-contracts
import Vector
import Framed

-- Consecutive vector instructions in an ordinary instruction stream.
-- The vector file and trace are live across scalar branches. Only
-- register numbers below 32 name architectural Q registers.
namespace Mixed
open Route Pause Lap Lanes

abbrev Bank := Nat → VectorStep.Quad
structure Data where
  log : Log
  q : Bank

def agrees (q u : Bank) := ∀ d, d < 32 → q d = u d

def legal : Lanes.Op → Bool
  | .loadPair d e n _ => d < 32 && e < 32 && d != e && n < 31
  | .merge _ d a b => d < 32 && a < 32 && b < 32
  | .reduce _ d a => d < 32 && a < 32
  | .copy d a => d < 31 && a < 32

def sourcesOK : Lanes.Op → Bool
  | .loadPair .. => true
  | .merge _ _ a b => a < 32 && b < 32
  | .reduce _ _ a => a < 32
  | .copy d a => a < 32 && d < 32

def accesses (a : Word) : List Word :=
  ((List.range 8).map (VectorStep.cell a)).reverse

def expand (xs : List Word) := (xs.flatMap accesses).map Event.read

def next (s : Route.State) (l : Data) (op : Lanes.Op) :=
  let y := VectorStep.concrete l.log.mem ⟨s.r,l.q,[]⟩ op
  ({s with r:=y.gpr},Data.mk ⟨l.log.mem,expand y.reads ++ l.log.events⟩ y.vec)

def fetch (pc w : Nat) : Option Route.Op := do
  if let some op := Lanes.decode w then
    guard (pc % 4 == 0 && legal op)
    return .plugin w
  let ins ← extended pc w
  -- The scalar-only policy uses slots above X31 as D registers.
  -- Reject those aliases here until both views share the same bits.
  match ins with
  | .pairD .. => none
  | .imm d _ => guard (d < 32)
  | _ => pure ()
  return ins

def policy : Policy Data (Outcome × Bank) where
  fetch := fetch
  call _ _ _ _ := none
  step w s l := (Lanes.decode w).map (next s l)
  done s l pc := some (.done s.r pc l.log,l.q)
  load a l := some (l.log.mem a,{l with log:={l.log with events:=.read a :: l.log.events}})
  store a w l := some {l with log:=⟨put l.log.mem a w,.write a w :: l.log.events⟩}
  load64 a l := some (Slot.load64 l.log.mem a,{l with log:=Framed.read l.log a})
  store64 a w l := some {l with log:=Framed.save l.log a w}

-- An installation check for any length, location or order of vector
-- operations. Check the actual lookup at each PC, including alignment.
def linked (c : Code) : Nat → List Nat → Bool
  | _, [] => true
  | pc, w::ws =>
    (c.lookup pc == some w) && pc % 4 == 0 &&
      ((Lanes.decode w).map legal == some true) && linked c (pc+4) ws

variable {m : Memory} {q : Bank} {v : Values} {f g : File}
  {op : Lanes.Op} {r : Regs} {i pc : Nat} {c : Code} {ws : List Nat}

theorem assign_ok {a b : Bank} {x : VectorStep.Quad} {d : Nat} (h : agrees a b) :
    agrees (assign a d x) (assign b d x) := by
  intro j hj
  simp only [assign,h j hj]

theorem localStep {b : Bank} {old : List Word} (h : agrees q b) (bound : sourcesOK op) :
    let x := VectorStep.concrete m ⟨r,q,[]⟩ op
    let y := VectorStep.concrete m ⟨r,b,old⟩ op
    x.gpr = y.gpr ∧ agrees x.vec y.vec ∧ y.reads = x.reads ++ old := by
  cases op with
  | loadPair => exact ⟨rfl,assign_ok (assign_ok h),rfl⟩
  | merge k d a b' =>
    simp only [sourcesOK,Bool.and_eq_true,decide_eq_true_eq] at bound
    refine ⟨rfl,?_,rfl⟩
    simp only [VectorStep.concrete,h a bound.1,h b' bound.2]
    exact assign_ok h
  | reduce k d a =>
    simp only [sourcesOK,decide_eq_true_eq] at bound
    refine ⟨rfl,?_,rfl⟩
    simp only [VectorStep.concrete,h a bound]
    exact assign_ok h
  | copy d a =>
    simp only [sourcesOK,Bool.and_eq_true,decide_eq_true_eq] at bound
    refine ⟨?_,h,rfl⟩
    simp only [VectorStep.concrete,h a bound.1]

def embed (m : Memory) (s : Route.State) (x : VectorStep.State)
    (old : List Event) (q : Bank) :=
  ({s with r := x.gpr},Data.mk ⟨m,expand x.reads ++ old⟩ q)

theorem joined {x : VectorStep.State} (s : Route.State) (old : List Event)
    (h : agrees q x.vec) (bound : sourcesOK op) :
    let a := embed m s x old q
    let y := VectorStep.concrete m x op
    ∃ u, agrees u y.vec ∧ next a.1 a.2 op = embed m s y old u := by
  obtain ⟨reg,vec,trace⟩ := localStep (r:=x.gpr) (old:=x.reads) (m:=m) h bound
  refine ⟨_,vec,?_⟩
  simp only [embed,next,reg,trace,expand,List.flatMap_append,List.map_append,List.append_assoc]

def goes (c : Code) (pc : Nat) (x : Route.State × Data) (n : Nat) :=
  execute c policy n pc x.1 x.2

-- Any convention may require a set of vector registers to survive.
-- The syntactic frame is conservative. Saving then restoring a changed
-- register would need a different argument.
def avoids (d : Nat) : Lanes.Op → Bool
  | .loadPair a b _ _ => d != a && d != b
  | .merge _ a _ _ | .reduce _ a _ => d != a
  | .copy .. => true

def untouched (ws : List Nat) (d : Nat) :=
  ws.all fun w => ((Lanes.decode w).map (avoids d)).getD true

def Keeps (ws : List Nat) (q u : Bank) :=
  ∀ d, untouched ws d → u d = q d

theorem allowed (h : legal op) : sourcesOK op := by
  cases op <;> simp [legal,sourcesOK] at * <;> omega

theorem preserve {d : Nat} (h : avoids d op) (s : State) (l : Data) :
    (next s l op).2.q d = l.q d := by
  cases op <;> simp [next,VectorStep.concrete,avoids,assign] at * <;> simp_all

theorem instruction {w : Nat} (loc : c.lookup pc = some w) (aligned : pc % 4 = 0)
    (dec : Lanes.decode w = some op) (ok : legal op)
    (start : Route.State × Data) (n : Nat) :
    goes c pc start (n+1) = goes c (pc+4) (next start.1 start.2 op) n := by
  have step : fetch pc w = some (.plugin w) := by simp [fetch,dec,aligned,guard,ok]
  simp only [goes,execute,policy,Int.natCast_nonneg,Int.not_lt.mpr,
    Int.toNat_natCast,List.contains_nil,Bool.false_and,Bool.false_eq_true,ite_false,
    loc,Option.bind,step,dec]
  rfl

-- The existing lane checker can be used in the middle of a procedure.
-- This is a continuation equality at every fuel, not a comparison of
-- two separate runs with manufactured flags or an empty prior trace.
theorem stream (site : linked c pc ws)
    (run : Lanes.run i ws f = some g)
    (s : Route.State) (old : List Event)
    (h : agrees q (VectorStep.realize m (r i) r v f).vec) :
    let x := VectorStep.realize m (r i) r v f
    let y := VectorStep.realize m (r i) r v g
    ∃ u, agrees u y.vec ∧ Keeps ws q u ∧ ∀ n,
      goes c pc (embed m s x old q) (n+ws.length) =
      goes c (pc+4*ws.length) (embed m s y old u) n := by
  induction ws generalizing pc f q with
  | nil =>
    cases run
    exact ⟨q,h,fun _ _ => rfl,fun _ => rfl⟩
  | cons w ws ih =>
    simp only [linked,Bool.and_eq_true,beq_iff_eq] at site
    obtain ⟨⟨⟨loc,aligned⟩,ok⟩,tail⟩ := site
    obtain ⟨inst,dec,valid⟩ := Option.map_eq_some_iff.mp ok
    cases st : Lanes.step i f inst with
    | none => simp [Lanes.run,dec,st] at run
    | some mid =>
      simp only [Lanes.run,dec,st,Option.bind_some,bind] at run
      have eq := joined (x:=VectorStep.realize m (r i) r v f) (m:=m) s old h (allowed valid)
      dsimp only at eq
      rw [VectorStep.simulate st] at eq
      obtain ⟨u,vec,first⟩ := eq
      obtain ⟨last,endOK,keeps,rest⟩ := ih tail run vec
      refine ⟨last,endOK,?_,?_⟩
      · intro d untouchedAll
        simp only [untouched,List.all_cons,Bool.and_eq_true,dec,Option.map_some,
          Option.getD_some] at untouchedAll
        rw [keeps d untouchedAll.2]
        have lifted := congrArg (fun a => a.2.q d) first
        exact lifted.symm.trans (preserve untouchedAll.1 _ _)
      intro n
      rw [List.length_cons,←Nat.add_assoc,instruction loc aligned dec valid,first,rest,
        show pc+4*(ws.length+1) = pc+4+4*ws.length by omega]

def bank (v : Values) : Bank := fun d k => low (v (4*d+k.val))

def flatten (q : Bank) : Values := fun i => q (i/4) ⟨i%4,by omega⟩

def normalized (q : Bank) := ∀ d, d < 32 → ∀ i, low (q d i) = q d i

theorem initial (v : Values) : normalized (bank v) :=
  fun _ _ _ => Calls.low_low _

theorem enter (h : normalized q) (m : Memory) (p : Word) (r : Regs) :
    agrees q (VectorStep.realize m p r (flatten q) {}).vec := by
  intro d hd
  funext i
  simp only [VectorStep.realize,VectorStep.value,incoming,Lanes.Expr.eval,
    VectorStep.input,ite_eq_left (show 4*d+i.val < 128 by omega),flatten]
  have fst : (4*d+i.val)/4 = d := by omega
  have snd : (⟨(4*d+i.val)%4,by omega⟩ : Fin 4) = i := Fin.ext (by dsimp;omega)
  rw [fst,snd,h d hd]

theorem leave {p : Word} (h : agrees q (VectorStep.realize m p r v f).vec) :
    normalized q := by
  intro d hd k
  rw [h d hd]
  exact VectorStep.narrow _ _

theorem high (site : linked c pc ws) (run : Lanes.run i ws f = some g)
    (j : Nat) (out : 32 ≤ j) : g.x j = f.x j := by
  induction ws generalizing pc f with
  | nil => cases run; rfl
  | cons w ws ih =>
    simp only [linked,Bool.and_eq_true,beq_iff_eq] at site
    obtain ⟨⟨_,ok⟩,tail⟩ := site
    obtain ⟨inst,dec,valid⟩ := Option.map_eq_some_iff.mp ok
    cases st : Lanes.step i f inst with
    | none => simp [Lanes.run,dec,st] at run
    | some mid =>
      simp only [Lanes.run,dec,st,Option.bind_some,bind] at run
      rw [ih tail run]
      cases inst <;> simp [Lanes.step,guard] at st
      · split at st
        · cases st;rfl
        · cases st
      · cases st;rfl
      · cases st;rfl
      · have good := allowed valid
        simp only [sourcesOK,Bool.and_eq_true,decide_eq_true_eq] at good
        cases st
        simp [assign,show j ≠ _ from Nat.ne_of_gt (Nat.lt_of_lt_of_le good.2 out)]

theorem logCells (p : Word) (chunks : List Nat) :
    expand (chunks.map (VectorStep.cell p)) =
      ((chunks.reverse.flatMap (fun j => (List.range 8).map (j+·))).map
        (VectorStep.cell p)).reverse.map Event.read := by
  unfold expand
  congr 1
  induction chunks with
  | nil => rfl
  | cons a l ih =>
    simp only [List.map_cons,List.flatMap_cons,List.reverse_cons,List.flatMap_append,
      List.flatMap_nil,List.map_nil,List.reverse_nil,List.nil_append,List.map_append,List.reverse_append,←ih,accesses,List.map_map]
    have eq : VectorStep.cell (VectorStep.cell p a) = VectorStep.cell p ∘ (a+·) := by
      funext j
      exact Envelope.plus p a j
    rw [eq]

-- A vector may consume earlier values. Forget the old vector file
-- only for scalar results whose checked masks exclude all live-ins.
def Closed (f : File) := ∀ j, j < 32 → f.x j = none ∨
  ∃ k mask, Lanes.sources f j k = some mask ∧ ∀ t, mask.testBit t → 128 ≤ t

theorem unique {k : Kind} {mask : Nat} {a b : Values} {x y : Word}
    (l : Exact k a mask x) (r : Exact k b mask y)
    (e : ∀ t, mask.testBit t → a t = b t) : x = y := by
  obtain ⟨i,hi,hx⟩ := l.taken
  obtain ⟨j,hj,hy⟩ := r.taken
  have h := l.bound j hj
  have g := r.bound i hi
  rw [e j hj,←hy] at h
  rw [←e i hi,←hx] at g
  cases k <;> simp only [Bounds,BitVec.le_def] at h g <;> apply BitVec.eq_of_toNat_eq <;> omega

theorem independent (site : linked c pc ws) (run : Lanes.run i ws {} = some f)
    (closed : Closed f) (a b : Values) (r : Regs) (m : Memory) :
    (VectorStep.realize m (r i) r a f).gpr =
      (VectorStep.realize m (r i) r b f).gpr := by
  funext j
  by_cases ok : j < 32
  · rcases closed j ok with none|⟨k,mask,good,after⟩
    · simp only [VectorStep.realize,scalar,none]
    apply unique (result good _ _) (result good _ _)
    intro t ht
    simp only [VectorStep.input,ite_eq_right (Nat.not_lt.mpr (after t ht))]
  have highReg : f.x j = Option.none := high site run _ (Nat.le_of_not_lt ok)
  simp only [VectorStep.realize,scalar,highReg]

-- Apply in a scalar graph. The flags and prior history pass through,
-- and the next block receives the actual, normalized Q registers.
theorem region (site : linked c pc ws) (run : Lanes.run i ws {} = some f)
    (closed : Closed f) (s : Route.State) (l : Log) (v : Values) (ok : normalized q) :
    let y := VectorStep.realize l.mem (s.r i) s.r v f
    let reads := ((addresses f).map (VectorStep.cell (s.r i))).reverse
    ∃ u, normalized u ∧ Keeps ws q u ∧ ∀ n,
      goes c pc (s,⟨l,q⟩) (n+ws.length) =
      goes c (pc+4*ws.length)
        ({s with r:=y.gpr},⟨⟨l.mem,reads.map Event.read ++ l.events⟩,u⟩) n := by
  obtain ⟨u,fit,kept,exec⟩ := stream site run s l.events (enter ok l.mem (s.r i) s.r)
  refine ⟨u,leave fit,kept,?_⟩
  intro n
  have e := exec n
  unfold embed at e
  rw [independent site run closed (flatten q) v] at e
  have hist : expand (VectorStep.realize l.mem (s.r i) s.r (flatten q) f).reads =
      ((addresses f).map (VectorStep.cell (s.r i))).reverse.map Event.read :=
    logCells _ _
  rw [hist] at e
  exact e

end Mixed
