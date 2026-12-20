# Two-arm Bernoulli bandit

Select either of two ad placements in each trial and observe a click (1) or no click (0). One of two traffic regimes is drawn once per episode and remains hidden. Within a regime, trials are independent conditional on the selected arms. A table gives the conditional click probabilities as quarter units. Prior masses need not sum to one; after any outcome, multiply each mass by that regime's likelihood numerator. A zero-mass branch contributes zero.

For horizon h and masses w, the Bellman result is an integer numerator over (w₀+w₁) × 4ʰ. Each admissible first action contributes its first-step success mass times 4ʰ⁻¹, plus the numerators of the two recursively optimized branches. This counts total clicks, not just the chance of at least one click. The oracle instead enumerates deterministic policy trees, both hidden regimes, and every complete outcome path. It exhausts all 625 likelihood tables, three priors and horizons 0–3. The short horizon is deliberate: full policy tree enumeration is doubly exponential. The lab illustrates the allocation question in Chapters 5 and 10, not Holland’s particular policies, independent arm priors, or changing regimes.

From the repository root:

```sh
python3 examples/bandit.py
rustc --edition=2021 -D warnings -O examples/bandit.rs -o /tmp/holland-bandit
/tmp/holland-bandit
```
