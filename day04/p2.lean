inductive Color where
  | red | orange | yellow | green | blue | violet
  deriving Repr, BEq, DecidableEq

def charToColor? : Char → Option Color
  | 'r' => some Color.red
  | 'o' => some Color.orange
  | 'y' => some Color.yellow
  | 'g' => some Color.green
  | 'b' => some Color.blue
  | 'v' => some Color.violet
  | _   => none

def isBarcodeChar (c : Char) : Bool :=
  c == 'r' || c == 'o' || c == 'y' || c == 'g' || c == 'b' || c == 'v' || c == '?'

def sliceConsistent : List (Option Color) → Option Color → Bool
  | [], _ => true
  | none :: xs, expected => sliceConsistent xs expected
  | some c :: xs, none => sliceConsistent xs (some c)
  | some c :: xs, some e => (c == e) && sliceConsistent xs (some e)

def takeEvery (p : Nat) (xs : List (Option Color)) : List (Option Color) :=
  match xs with
  | [] => []
  | x :: rest => x :: takeEvery p (rest.drop (p - 1))
termination_by xs.length
decreasing_by
  simp_wf
  cases p <;> simp_all [Nat.lt_succ_of_le]

def isPeriodValid (barcode : List (Option Color)) (p : Nat) : Bool :=
  (List.range p).all fun offset =>
    sliceConsistent (takeEvery p (barcode.drop offset)) none

def minInstructionsSingle (raw : String) : Nat :=
  let barcode := (raw.toList.filter isBarcodeChar).map charToColor?
  let n := barcode.length
  if n == 0 then 0
  else
    let candidates := (List.range n).map (· + 1)
    match candidates.find? (isPeriodValid barcode) with
    | some p => p
    | none   => n

def main : IO Unit := do
  let stdin ← IO.getStdin
  let rawInput ← stdin.readToEnd
  IO.println s!"Aloha, Elves! Giant barcode instructions should be: {minInstructionsSingle rawInput}"

#eval
  let sample := "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r"
  minInstructionsSingle sample

-- Prints the answer for the real puzzle input (run from the day04 directory)
#eval do
  let input ← IO.FS.readFile "input.txt"
  IO.println s!"p2 answer: {minInstructionsSingle input}"
