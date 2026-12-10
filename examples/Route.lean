inductive Token where | scanned
inductive Badge where | verified
inductive Permit where | issued
  deriving DecidableEq

def route (audit : Badge → Permit) (scan : Token → Badge) (item : Token) : Permit :=
  audit (scan item)

-- The equality mentions term parameters. This is not an STLC type.
theorem route_unfolds (audit : Badge → Permit) (scan : Token → Badge) (item : Token) :
    route audit scan item = audit (scan item) := rfl

example : route (fun _ => .issued) (fun _ => .verified) .scanned = .issued := rfl

#print axioms route_unfolds
