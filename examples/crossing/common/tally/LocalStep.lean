-- @ref LLP 0049.017.014#carrying-a-local-step
import Lap

-- A frame rule for any successful invocation of the graph interpreter
-- with explicit u32 transactions. The set of replaced cells need not
-- be contiguous. Memory here is the interpreter's cell map.
namespace LocalStep
open Route Lap

structure Layer where
  replace : Word → Bool
  values : Memory

def Layer.apply (s : Layer) (m : Memory) : Memory :=
  fun a => if s.replace a then s.values a else m a

def Layer.push (s : Layer) (l : Log) : Log := {l with mem := s.apply l.mem}

def address : Event → Word
  | .read a | .write a _ => a

def Free (s : Layer) (l : Log) := ∀ e ∈ l.events, s.replace (address e) = false

def logOf : Outcome → Log
  | .next _ l | .done _ _ l => l

def lift (s : Layer) : Outcome → Outcome
  | .next r l => .next r (s.push l)
  | .done r pc l => .done r pc (s.push l)

-- The backwards implication about the earlier log is important. A
-- touched cell cannot be excused by observing only the final value.
def Carries (s : Layer) (l : Log) (old new : Option Outcome) :=
  ∀ y, old = some y → Free s (logOf y) → Free s l ∧ new = some (lift s y)

def read (l : Log) (a : Word) : Log := {l with events := .read a :: l.events}
def write (l : Log) (a v : Word) : Log := ⟨put l.mem a v,.write a v :: l.events⟩

-- Boundary hooks may terminate or reject. They cannot synthesize
-- transactions, drop an earlier event or change the memory.
def Terminal (s : Layer) (l : Log) (old new : Option Outcome) :=
  ∀ y, old = some y → logOf y = l ∧ new = some (lift s y)

theorem Terminal.carries {s l old new} (endAt : Terminal s l old new) :
    Carries s l old new := by
  intro y edge free
  obtain ⟨same,out⟩ := endAt y edge
  rw [same] at free
  exact ⟨free,out⟩

structure Traced (p : Policy Log Outcome) : Prop where
  stop : ∀ s l, p.canStop (Layer.push s l) = p.canStop l
  observe : ∀ s l r act, Terminal s l (p.obs r l act) (p.obs r (s.push l) act)
  finish : ∀ s l r pc, Terminal s l (p.done r l pc) (p.done r (s.push l) pc)
  calls : ∀ target pc r l, p.call target pc r l = none
  loads : ∀ a l, p.load a l = some (l.mem a,read l a)
  stores : ∀ a v l, p.store a v l = some (write l a v)
  noByteLoad : ∀ a l, p.load8 a l = none
  noWideLoad : ∀ a l, p.load64 a l = none
  noWideStore : ∀ a v l, p.store64 a v l = none
  noStep : ∀ w s l, p.step w s l = none

theorem impossible {s l other} : Carries s l none other := by
  intro y h; cases h

theorem reading {s : Layer} {l a} {x : Option Outcome} {k : Word → Option Outcome}
    (step : Carries s (read l a) x (k (l.mem a))) :
    Carries s l x (k ((s.push l).mem a)) := by
  intro y ok free
  obtain ⟨past,done⟩ := step y ok free
  have outside : s.replace a = false := past (.read a) (by simp [read])
  refine ⟨fun e h => past e (List.mem_cons_of_mem _ h),?_⟩
  simpa only [Layer.push,Layer.apply,outside,Bool.false_eq_true,ite_false] using
    (show k (l.mem a) = some (lift s y) from done)

theorem writing {s : Layer} {l a v} {x : Option Outcome} {k : Log → Option Outcome}
    (step : Carries s (write l a v) x (k (s.push (write l a v)))) :
    Carries s l x (k (write (s.push l) a v)) := by
  intro y ok free
  obtain ⟨past,done⟩ := step y ok free
  have outside : s.replace a = false := past (.write a v) (by simp [write])
  have eq : write (s.push l) a v = s.push (write l a v) := by
    simp only [write,Layer.push,Log.mk.injEq,and_true]
    funext i
    by_cases h : i = a
    · subst i;simp [Layer.apply,put,outside]
    · simp [Layer.apply,put,h]
  exact ⟨fun e h => past e (List.mem_cons_of_mem _ h),by rw [eq];exact done⟩

theorem readStep (s : Layer) (l : Log) (a : Word) (k : Word → Log → Option Outcome)
    (recurs : ∀ w l', Carries s l' (k w l') (k w (s.push l'))) :
    Carries s l (k (l.mem a) (read l a)) (k ((s.push l).mem a) (read (s.push l) a)) :=
  reading (s:=s) (l:=l) (a:=a) (k:=fun w => k w (read (s.push l) a)) (recurs _ _)

theorem writeStep (s : Layer) (l : Log) (a v : Word) (k : Log → Option Outcome)
    (recurs : ∀ l', Carries s l' (k l') (k (s.push l'))) :
    Carries s l (k (write l a v)) (k (write (s.push l) a v)) :=
  writing (k:=k) (recurs _)

set_option maxHeartbeats 500000 in
theorem carry {p : Policy Log Outcome} (ok : Traced p) (code : Code)
    (s : Layer) (n : Nat) (pc : Int) (r : State) (l : Log) :
    Carries s l (execute code p n pc r l) (execute code p n pc r (s.push l)) := by
  induction n generalizing pc r l with
  | zero => exact impossible
  | succ n ih =>
    rw [execute,execute,ok.stop]
    split
    · exact impossible
    split
    · exact (ok.observe _ _ _ _).carries
    generalize (code.lookup pc.toNat).bind (p.fetch pc.toNat) = found
    cases found with
    | none => exact impossible
    | some op =>
      cases op <;> try dsimp only [byZero]
      all_goals try exact ih _ _ _
      all_goals try exact (ok.observe _ _ _ _).carries
      all_goals try exact (ok.finish _ _ _ _).carries
      all_goals try (simp only [ok.noStep,ok.calls,ok.noByteLoad,ok.noWideLoad,ok.noWideStore,bind,Option.bind] <;> exact impossible)
      all_goals try
        (repeat' first | exact impossible | exact ih _ _ _ | split)
        done
      case pairD pop => cases pop <;> simp only [ok.noWideLoad,ok.noWideStore,bind,Option.bind] <;> exact impossible
      case slot read => cases read <;> simp only [ok.noWideLoad,ok.noWideStore,bind,Option.bind] <;> exact impossible
      case storePair wide =>
        cases wide <;> simp only [Bool.false_eq_true,ite_false,ite_true,ok.noWideStore,ok.stores,bind,Option.bind]
        · refine writeStep _ _ _ _ (fun z => execute code p n (pc+4) r (write z _ _)) ?_
          intro z
          exact writeStep _ _ _ _ (execute code p n (pc+4) r) (ih _ _)
        · exact impossible
      all_goals simp only [ok.loads,ok.stores,bind,Option.bind]
      case store32 d a i | storeOffset d a i => exact writeStep _ _ _ _ (execute code p n (pc+4) r) (ih _ _)
      case load32 d a i | loadX32 d a i =>
        exact readStep _ _ _ (fun w => execute code p n (pc+4) (r.set d (low w))) (fun _ => ih _ _)
      case loadOffset d a k post =>
        refine readStep _ _ _ (fun w => execute code p n (pc+4)
            (if (post == 0) then r.set d (low w) else (r.set d (low w)).set a
              (r.r a + BitVec.ofNat 64 post))) (fun _ => ih _ _)
      case loadPairW d e a k =>
        let addr := r.r a + BitVec.ofNat 64 k
        let next := fun x y => execute code p n (pc+4) ((r.set d (low x)).set e (low y))
        refine readStep _ _ addr (fun x z => next x (z.mem (addr+4)) (read z (addr+4))) ?_
        intro x z
        exact readStep _ _ _ (next x) (fun _ => ih _ _)
end LocalStep
