import unittest
from itertools import product

from examples.check_term import Arrow, Var, Lam, App, TOKEN, BADGE, PERMIT, infer, route


class TypeTests(unittest.TestCase):
    def test_route_and_shadowing(self):
        self.assertEqual(infer(route()),
            Arrow(Arrow(BADGE, PERMIT), Arrow(Arrow(TOKEN, BADGE), Arrow(TOKEN, PERMIT))))
        self.assertEqual(infer(Lam("x", TOKEN, Lam("x", BADGE, Var("x")))),
            Arrow(TOKEN, Arrow(BADGE, BADGE)))

    def test_scope_and_errors(self):
        ctx = (("x", TOKEN),)
        with self.assertRaisesRegex(ValueError, "unbound: missing"):
            infer(Lam("x", BADGE, Var("missing")), ctx)
        self.assertEqual(infer(Var("x"), ctx), TOKEN)
        with self.assertRaisesRegex(ValueError, "not a function"):
            infer(App(Var("x"), Var("x")), ctx)

    def test_application_matrix(self):
        cases = (TOKEN, BADGE, Arrow(TOKEN, BADGE), Arrow(BADGE, TOKEN))
        for i, j, k in product(range(len(cases)), repeat=3):
            ctx = (("f", Arrow(cases[i], cases[k])), ("x", cases[j]))
            term = App(Var("f"), Var("x"))
            if i == j:
                self.assertEqual(infer(term, ctx), cases[k])
            else:
                with self.assertRaisesRegex(ValueError, "argument type mismatch"):
                    infer(term, ctx)
