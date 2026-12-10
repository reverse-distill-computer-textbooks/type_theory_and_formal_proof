use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ty {
    Atom(&'static str),
    Arrow(Box<Ty>, Box<Ty>),
}

fn arrow(a: Ty, b: Ty) -> Ty {
    Ty::Arrow(Box::new(a), Box::new(b))
}

impl fmt::Display for Ty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Atom(n) => write!(f, "{n}"),
            Self::Arrow(a, b) => write!(f, "({a} -> {b})"),
        }
    }
}

enum Term {
    Var(&'static str),
    Lam(&'static str, Ty, Box<Term>),
    App(Box<Term>, Box<Term>),
}
use Term::*;

fn lam(n: &'static str, a: Ty, t: Term) -> Term {
    Lam(n, a, Box::new(t))
}
fn app(f: Term, x: Term) -> Term {
    App(Box::new(f), Box::new(x))
}

#[derive(Debug, PartialEq, Eq)]
enum CheckError {
    Unbound(&'static str),
    NotFunction,
    DomainMismatch,
}

fn infer(term: &Term, ctx: &mut Vec<(&'static str, Ty)>) -> Result<Ty, CheckError> {
    match term {
        Var(n) => ctx.iter().rev().find(|(bound, _)| bound == n)
            .map(|(_, ty)| ty.clone()).ok_or(CheckError::Unbound(n)),
        Lam(n, a, body) => {
            ctx.push((n, a.clone()));
            let result = infer(body, ctx);
            ctx.pop(); // also restore context when the body fails
            result.map(|b| arrow(a.clone(), b))
        }
        App(f, x) => {
            let Ty::Arrow(a, b) = infer(f, ctx)? else {
                return Err(CheckError::NotFunction);
            };
            if infer(x, ctx)? != *a {
                return Err(CheckError::DomainMismatch);
            }
            Ok(*b)
        }
    }
}

const TOKEN: Ty = Ty::Atom("Token");
const BADGE: Ty = Ty::Atom("Badge");
const PERMIT: Ty = Ty::Atom("Permit");

fn route() -> Term {
    lam("audit", arrow(BADGE, PERMIT),
        lam("scan", arrow(TOKEN, BADGE),
            lam("item", TOKEN,
                app(Var("audit"), app(Var("scan"), Var("item"))))))
}

fn main() {
    println!("{}", infer(&route(), &mut vec![]).expect("well-typed route"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_and_shadowing() {
        assert_eq!(infer(&route(), &mut vec![]),
            Ok(arrow(arrow(BADGE, PERMIT), arrow(arrow(TOKEN, BADGE), arrow(TOKEN, PERMIT)))));
        assert_eq!(infer(&lam("x", TOKEN, lam("x", BADGE, Var("x"))), &mut vec![]),
            Ok(arrow(TOKEN, arrow(BADGE, BADGE))));
    }

    #[test]
    fn errors_and_scope_restoration() {
        let mut ctx = vec![("x", TOKEN)];
        assert_eq!(infer(&lam("x", BADGE, Var("missing")), &mut ctx), Err(CheckError::Unbound("missing")));
        assert_eq!(ctx, vec![("x", TOKEN)]);
        assert_eq!(infer(&app(Var("x"), Var("x")), &mut ctx), Err(CheckError::NotFunction));
    }

    #[test]
    fn application_matrix() {
        let cases = [TOKEN, BADGE, arrow(TOKEN, BADGE), arrow(BADGE, TOKEN)];
        for (i, domain) in cases.iter().enumerate() {
            for (j, actual) in cases.iter().enumerate() {
                for result in &cases {
                    let mut ctx = vec![("f", arrow(domain.clone(), result.clone())), ("x", actual.clone())];
                    let expected = if i == j { Ok(result.clone()) } else { Err(CheckError::DomainMismatch) };
                    assert_eq!(infer(&app(Var("f"), Var("x")), &mut ctx), expected);
                }
            }
        }
    }
}
