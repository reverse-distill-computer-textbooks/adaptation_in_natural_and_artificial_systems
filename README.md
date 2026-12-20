# Adaptation in Natural and Artificial Systems

An independent study companion to John H. Holland, *Adaptation in Natural and Artificial Systems*, MIT Press/Bradford Books 1992 reissue (paperback ISBN 9780262581110, electronic ISBN 9780262275552). The guide follows all ten chapters and the printed section order. The questions, diagrams and software examples are original.

- [Chapter index](CHAPTERS.md)
- [Python and Rust lab](examples.md)
- [Sources and edition notes](REFERENCES.md)

Run `python3 -m http.server 8000` from the checkout and open `http://localhost:8000/` for the searchable reader. The browser fetches public Markdown-rendering libraries; the Markdown is also readable directly. GitHub Pages is not enabled.

## Edition scope

The requested University of Michigan Press first edition was published in 1975. This guide uses the explicitly labeled 1992 reissue because the full original section sequence could not be independently established. Chapter 10 is specific to the later edition. Chapter 4 has no listed numbered sections.

## Finite-horizon bandit

If two cache policies have uncertain hit rates, the next trial both earns a reward and teaches you which policy to try later. The lab compares a memoized optimum to explicit finite policy-tree enumeration. It illustrates the trial-allocation problem, not a general-purpose optimizer, proof of a historical theorem, or model of an actual cache.

![Policy-tree branches after the first trial](diagrams/trials.svg)
