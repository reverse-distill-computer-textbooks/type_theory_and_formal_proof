# Appendix D · Derivation rules for λD

## Editorial guide: identify the judgment and its context

When checking a derivation, read the context and any separate collection of definitions before applying a rule. A variable declared in a context can be used in subsequent well-formed judgments, but a free variable appearing only in a suggested result is not available. Treat omitted context as a presentation convenience, not a rule.

## Editorial worked check: locate the rule boundary

Given A a type, a:A, and f:A→A, application yields f a:A. Abstracting over a under the right context yields a function of type A→A if f does not depend on that bound variable. In a derivation with a named definition, distinguish its well-formed introduction from later instantiation, unfolding, and conversion.

**Exam Q&A.** Can conversion make an ill-scoped term legal? No. Conversion relates appropriate types in a valid derivation; it cannot introduce a missing free variable.
