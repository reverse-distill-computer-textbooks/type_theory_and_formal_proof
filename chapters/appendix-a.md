# Appendix A · Logic in λD

## A.1 Constructive propositional logic

A constructive proof of P∧Q supplies evidence of P and of Q. To derive Q∧P, project both components and introduce the pair in swapped order. This proof uses no classical principle; avoid invoking classical reasoning for operations that already have direct evidence.

## A.2 Classical propositional logic

A classical extension can permit eliminating double negation for arbitrary propositions. Contrast proving ¬¬P→P in that setting with the constructive map P→¬¬P, which turns evidence of P and ¬P into contradiction. Direction matters; recording a classical dependency does not invalidate it, but makes the contract clear.

## A.3 Constructive predicate logic

Universal elimination supplies a specified element to a universal proof; existential introduction supplies a witness and evidence. From a proof that every person has property P and a given person a, derive P(a); only with a chosen witness can you immediately introduce existence. A universal statement over an empty domain supplies no individual.

## A.4 Classical predicate logic

Classical reasoning supports equivalences such as moving from ¬∀x P(x) to ∃x ¬P(x). Constructively, an explicit counterexample easily refutes the universal statement, but a proof that the universal fails does not automatically provide a witness. Track which direction was used.

**Exam Q&A.** Which implication follows directly from a counterexample: ∃x ¬P(x)→¬∀x P(x), or its converse? The first; apply the universal claim to the counterexample.
