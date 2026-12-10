"""Type synthesis for Church-style simply typed lambda terms."""
from __future__ import annotations
from dataclasses import dataclass


@dataclass(frozen=True)
class Atom:
    name: str

    def __str__(self) -> str:
        return self.name


@dataclass(frozen=True)
class Arrow:
    domain: Type
    result: Type

    def __str__(self) -> str:
        return f"({self.domain} -> {self.result})"


Type = Atom | Arrow


@dataclass(frozen=True)
class Var:
    name: str


@dataclass(frozen=True)
class Lam:
    name: str
    domain: Type
    body: Term


@dataclass(frozen=True)
class App:
    fn: Term
    arg: Term


Term = Var | Lam | App
Context = tuple[tuple[str, Type], ...]


def infer(term: Term, context: Context = ()) -> Type:
    match term:
        case Var(name):
            for bound, ty in reversed(context):
                if bound == name:
                    return ty
            raise ValueError(f"unbound: {name}")
        case Lam(name, domain, body):
            return Arrow(domain, infer(body, context + ((name, domain),)))
        case App(fn, arg):
            fn_ty = infer(fn, context)
            if not isinstance(fn_ty, Arrow):
                raise ValueError("callee is not a function")
            if infer(arg, context) != fn_ty.domain:
                raise ValueError("argument type mismatch")
            return fn_ty.result
        case _:
            raise TypeError("unrecognized AST node")


TOKEN = Atom("Token")
BADGE = Atom("Badge")
PERMIT = Atom("Permit")


def route() -> Term:
    return Lam("audit", Arrow(BADGE, PERMIT),
           Lam("scan", Arrow(TOKEN, BADGE),
           Lam("item", TOKEN,
               App(Var("audit"), App(Var("scan"), Var("item"))))))


if __name__ == "__main__":
    print(infer(route()))
