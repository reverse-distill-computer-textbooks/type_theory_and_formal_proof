# Start here

This companion follows the 2014 Cambridge edition of *Type Theory and Formal Proof: An Introduction*, by Rob Nederpelt and Herman Geuvers. The [publisher’s contents](https://assets.cambridge.org/97811070/36505/frontmatter/9781107036505_frontmatter.pdf) controls the chapter and section numbering. Short topic labels are sometimes paraphrased. Explanations, figures, and practice are independent.

## The three layers to keep separate

1. **Terms and types.** In the untyped calculus you can substitute and reduce terms without making typing judgments. Adding annotated arrows gives a syntax-directed way to check that an application respects its domain.
2. **Judgments and definitions.** The lambda cube lets the result of a product depend on different classes of arguments. In the Calculus of Constructions, proof objects are terms too. Named definitions let you avoid restating derivations; unfolding a definition is computation, not a new logical assumption.
3. **Mathematics on top.** Once you choose primitives and assumptions, build definitions and lemmas in a dependency order. Keep definitional equalities, which the checker can recognize through conversion, apart from propositional equalities, which require proof terms.

Study by writing the context beside the goal. For every binder, write down what becomes available inside its scope and what is discharged when you leave. In the number theory chapters, mark which facts are definitions and which are consequences of explicitly stated axioms.

## Lab: check an annotated term

The terms in this lab describe a toy token-processing function: `scan` turns a Token into a Badge, then `audit` turns a Badge into a Permit. Lambda-bound parameter types are part of the syntax. The type checker assembles the result from variable lookup, abstraction, and application. It does not execute either parameter function to learn the return type.

![Typing a two-stage pipeline. The shared Badge type must agree before drawing the arrow from Token to Permit.](assets/type-route.svg)

- [Python type checker](examples/check_term.py)
- [Rust type checker](examples/check_term.rs)
- [Lean's checked definition and equality](examples/Route.lean)

If you reverse `audit` and `scan`, the inner application fails before the outer one can be checked. If an inner abstraction reuses a name, lookup must choose the most recent binding. The error case is important: exiting a failed check must not leave a spurious inner binding in the enclosing context.

Lean checks the corresponding definition and a pointwise equality that follows by unfolding. The proposition mentions concrete term parameters. The runtime models are STLC only: they do not implement dependent types, proof checking, or the conversion rules of λD. For the transition, compare [simply typed terms](chapters/02.md), [term-dependent types](chapters/05.md), and [named definitions](chapters/09.md).
