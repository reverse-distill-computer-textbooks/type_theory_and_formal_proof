# Type Theory and Formal Proof: study guide

Independent companion to Rob Nederpelt and Herman Geuvers, *Type Theory and Formal Proof: An Introduction* (Cambridge University Press, 2014, ISBN 9781107036505). All 16 chapters and four appendices follow the [publisher’s contents](https://assets.cambridge.org/97811070/36505/frontmatter/9781107036505_frontmatter.pdf). Topic labels may be paraphrased; section numbers are preserved. No textbook prose, diagrams, exercises, or proof listings are reproduced.

## Read

From the repository root, run `python3 -m http.server 8000 --bind 127.0.0.1` and open [the local reader](http://127.0.0.1:8000/). It offers a matching chapter index, section navigation, full-text search, and source previews. Markdown rendering, sanitization, and code highlighting load from version-pinned CDNs. You can also read [the Markdown introduction](start.md) or open the files in [the chapter index](chapters.json) directly.

## Run

```sh
python3 -m unittest discover -s tests -v
python3 examples/check_term.py

rustc --edition=2021 --test examples/check_term.rs -o /tmp/type-term-tests
/tmp/type-term-tests
rustc --edition=2021 examples/check_term.rs -o /tmp/type-term
/tmp/type-term

lean examples/Route.lean
```

The Python (3.10+) and Rust demos both print `((Badge -> Permit) -> ((Token -> Badge) -> (Token -> Permit)))`. Each test suite covers 64 application cases and direct scope, lookup, and failure cases. The Lean 4.24.0 example checks the corresponding definition and its pointwise unfolding equation without axioms. It is a comparison, not an implementation of the book’s λD.

The [MIT license](LICENSE) covers this companion’s original files, not the referenced book.
