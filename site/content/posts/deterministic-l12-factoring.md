> **No impact on RSA:** None of the classical algorithms here run in polynomial time or speed up practical RSA factoring. Heuristic GNFS stays at $L_N[1/3, 1.923]$, and our calibrated RSA-1024 lower bound sits at $2^{64.72}$ bit-ops. Because traditional peer review of the companion Lean-verified GRH/QRH proofs is ongoing, results using a Dirichlet zero-free strip are kept separate from completely GRH-free results.

I am a software engineer, not a number theorist. What started as an afternoon curiosity about visualizing integers as vectors of prime exponents — and a single preprint on almost-all deterministic $L_N[1/2]$ factoring — grew into a broader body of preprints and Lean 4 formalizations in [samuelscheit/math](https://github.com/samuelscheit/math).

This post summarizes only the noteworthy and breakthrough findings. Subexponential runtimes use the standard notation $L_N[\alpha, c] := \exp(c\,(\ln N)^\alpha (\ln\ln N)^{1-\alpha})$ with $L := \ln N$ and $L_2 := \ln\ln N$, where $\alpha = 1$ is exponential, $\alpha = 0$ is polynomial, and smaller $\alpha$ or smaller $c$ is asymptotically faster.

<figure><img loading="lazy" src="/media/factoring/01-complexity-reductions.svg" alt="Overview of complexity reductions in exponent alpha and constant c across class-group structure, worst-case and almost-all deterministic factoring, Las Vegas factoring, and quadratic nonresidues"><figcaption>Main asymptotic reductions across deterministic and Las Vegas factoring, class-group structure, and quadratic nonresidues, including the zoomed Dirichlet-strip crossing below heuristic GNFS (1.923).</figcaption></figure>

## At a glance

| Problem | Prior best | New result |
| :--- | :--- | :--- |
| [Las Vegas factoring (no GRH)](https://github.com/samuelscheit/math/blob/master/paper/unconditional_effective_l13_factoring_v4.pdf) | $L_N[1/3, 105]$ | $L_N[1/3, 2.374]$ |
| [Las Vegas factoring (Dirichlet strip)](https://github.com/samuelscheit/math/blob/master/paper/unconditional_effective_l13_factoring_v4.pdf) | $L_N[1/3, 1.943]$ (GRH) | $L_N[1/3, 1.91395]$ (below GNFS) |
| [Worst-case deterministic factoring](https://github.com/samuelscheit/math/blob/master/paper/unconditional_deterministic_l23_factoring_and_l12_qnr_v2.pdf) | $\exp(3(\ln N)^{3/4})$ (no GRH) | $L_N[2/3, 11.01]$ |
| [Worst-case det. factoring + BTN](https://github.com/samuelscheit/math/blob/master/paper/grh_free_l216_streaming_kidx_factoring.pdf) | $\exp(O(L^{2/3} L_2^{1/6}))$ (GRH) | $\exp(O(L^{2/3} L_2^{1/6}))$ (no GRH) |
| [Deterministic $N^{1/5}$ record](https://github.com/samuelscheit/math/blob/master/scratch/hunt-q2-rank3-coppersmith-stanica-cm-sieve.py) | $N^{1/5}\exp(-\frac{\ln(4/3)}{50}\frac{L}{L_2})$ | $N^{1/5}\exp(-\frac{\ln(4/3)}{25}\frac{L}{L_2})$ ($2\times$) |
| [Almost-all deterministic factoring](https://github.com/samuelscheit/math/blob/master/paper/almost_all_deterministic_l12_factoring_v2.pdf) | $L_N[3/4, o(1)]$ (no GRH) | $L_N[1/2, 6]$ and $L_N[1/3 + o(1)]$ |
| [Class-group $\{2,3,5\}$-Sylow](https://github.com/samuelscheit/math/blob/master/paper/almost_all_deterministic_class_group_structure.pdf) | $O(D^{1/4+\varepsilon})$ (no GRH) | $L_D[1/2, 6.5]$ (det., almost all) |
| [Quadratic nonresidues (no GRH)](https://github.com/samuelscheit/math/blob/master/paper/unconditional_deterministic_l23_factoring_and_l12_qnr_v2.pdf) | $L_p[1/2, 13]$ | $L_p[1/2, 0.707]$ (det., $1/\sqrt{2}$) |
| [Unconditional Regev quantum](https://github.com/samuelscheit/math/blob/master/paper/unconditional_elementary_regev_quantum_factoring.pdf) | $O(n^{3/2}\log^3 n)$ gates, $e^{42(d+r)}$ | $O(n^{3/2}\log^{5/2} n)$ gates, $O(n\log n)$ qubits, $e^{2.72 d}$ |
| [Smale's 4th problem ($\tau$)](https://github.com/samuelscheit/math/blob/master/paper/smale_fourth_problem_tau_and_factoring_conservation_v2.pdf) | $O(M^{1/2})$ sep. single-out | $L_M[2/3]$ sep. single-out; records 32/60/90/120 |
| [Prime-root $+1$-shift systems](https://github.com/samuelscheit/math/blob/master/paper/primeroot_number_systems_and_26_radicals_v2.pdf) | Open | Exact 26 radicals; unique $\mathbb{N}_{>0}$; Balmer–Rydberg |

## Rigorous Las Vegas factoring below classical GNFS

Classical GNFS achieves $L_N[1/3, 1.923]$ only heuristically, assuming unproven smoothness and mod-2 linear-algebra conjectures even under GRH. Prior rigorous worst-case Las Vegas bounds stood at $L_N[1/3, 1.943]$ under GRH and $L_N[1/3, 105]$ unconditionally.

Replacing mod-2 square roots with Ray Class Group odd-part powering over an asymmetric star of number fields removes all smoothness and $\mathbb{F}_2$ heuristics for every composite $N \ge 4$ ([preprint](https://github.com/samuelscheit/math/blob/master/paper/unconditional_effective_l13_factoring_v4.pdf), [Lean 4](https://github.com/samuelscheit/math/tree/master/lean/WorstCaseL13)):

- **Completely GRH-free:** cuts the unconditional constant **$44\times$**, from $105$ down to **$L_N[1/3, 2.374]$** — close to its proved $2.370$ architectural floor.
- **Strictly below heuristic GNFS:** reaches **$L_N[1/3, 1.91395]$** for all composite $N$, lowering the assumption from full GRH down to a **shrinking Dirichlet zero-free strip** $\operatorname{Re} s > 1 - C(L_2/L)^{1/3}$ with no Dedekind $\zeta_K$ assumptions.

## Deterministic factoring: worst-case, almost-all, and practical bounds

Without randomness or GRH, four results advance the deterministic frontier:

- **[Worst-case literal $L_N[2/3]$](https://github.com/samuelscheit/math/blob/master/paper/unconditional_deterministic_l23_factoring_and_l12_qnr_v2.pdf)** ([Lean 4](https://github.com/samuelscheit/math/tree/master/lean/Paper4Det)): pushes unconditional deterministic factoring for every composite $N \ge 4$ from $\exp(3(\ln N)^{3/4})$ down to literal **$L_N[2/3, 11.01]$** in $L_N[1/3, 4.85]$ space, alongside exact dual proofs showing why this architecture hits a $\theta^* = 2/3$ wall.
- **[GRH-free $\exp(O(L^{2/3} L_2^{1/6}))$ in $L_N[1/3]$ space](https://github.com/samuelscheit/math/blob/master/paper/grh_free_l216_streaming_kidx_factoring.pdf):** eliminates Dirichlet GRH from Shunia's Boolean-tensor-network factoring bound and bypasses Korb's resident-certificate space barrier via one-pass streaming, remaining conditional only on the external 2026 tensor-contraction primitive.
- **[Almost-all $L_N[1/2, 6]$](https://github.com/samuelscheit/math/blob/master/paper/almost_all_deterministic_l12_factoring_v2.pdf)** ([Lean 4](https://github.com/samuelscheit/math/tree/master/lean/AlmostAllL12)) and **[$L_N[1/3 + o(1)]$](https://github.com/samuelscheit/math/blob/master/paper/unconditional_effective_l13_factoring.pdf)**: tightens my earlier almost-all deterministic $L_N[1/2]$ result down to **$L_N[1/2, 6]$** with a super-polylogarithmic exception rate (plus a matching $2\sqrt{2}$ lower bound for black-box sumset harvesters), and lifts the approach to **$L_N[1/3 + o(1)]$** deterministically for almost all balanced semiprimes.
- **[Unconditional $2\times$ deterministic $N^{1/5}$ record](https://github.com/samuelscheit/math/blob/master/scratch/hunt-q2-rank3-coppersmith-stanica-cm-sieve.py):** doubles the unconditional subexponential saving on general-$N$ deterministic $N^{1/5}$ factoring over Stănică (2026), from $N^{1/5}\exp(-\frac{\ln(4/3)}{50}\frac{L}{L_2})$ to **$N^{1/5}\exp(-\frac{\ln(4/3)}{25}\frac{L}{L_2})$**, halving the crossover bit-length.

## Class groups, quadratic nonresidues, and quantum factoring

Three adjacent problems saw sharp standalone improvements:

- **[Class-group $\{2,3,5\}$-Sylow structure](https://github.com/samuelscheit/math/blob/master/paper/almost_all_deterministic_class_group_structure.pdf):** prior deterministic algorithms for $\operatorname{Cl}(-D)$ remained exponential ($O(D^{1/4+\varepsilon})$ unconditionally, $O(D^{1/5+\varepsilon})$ under GRH). Combining the deterministic relation engine with genus theory, Davenport–Heilbronn, and average 5-torsion computes the exact $\{2,3,5\}$-Sylow subgroups for almost all discriminants in deterministic **$L_D[1/2, 6.5]$** time without GRH — and isolates the $\mathbb{F}_q$-rank obstructions blocking $q \ge 7$.
- **[GRH-free deterministic quadratic nonresidues](https://github.com/samuelscheit/math/blob/master/paper/unconditional_deterministic_l23_factoring_and_l12_qnr_v2.pdf):** a norm-collapse identity eliminates biquadratic class-group computations and cuts the GRH-free deterministic quadratic nonresidue bound **$18.4\times$** in the exponent, from $L_p[1/2, 13]$ down to **$L_p[1/2, 1/\sqrt{2}] \approx L_p[1/2, 0.707]$**.
- **[Elementary unconditional Regev quantum factoring](https://github.com/samuelscheit/math/blob/master/paper/unconditional_elementary_regev_quantum_factoring.pdf)** ([Lean 4](https://github.com/samuelscheit/math/tree/master/lean/RegevQuantum)): Pilatte (2026) made Regev's quantum factoring unconditional via Dirichlet $L$-function zero-density estimates at $O(n^{3/2}\log^3 n)$ gates/call, $O(n\log^2 n)$ qubits, $O(\sqrt{n})$ calls, and basis norm $e^{42(d+r)}$. Replacing all $L$-functions with a 5-line elementary moment lemma and $L^1$ Discrete Gaussian transference slashes the basis bound to **$e^{2.72 d}$** ($e^{(2+o(1))d}$ asymptotically) while simultaneously improving Pilatte on all three circuit metrics: **$O(n^{3/2}\log^{5/2} n)$ gates/call**, **$O(n\log n)$ qubits**, and **$O(\sqrt{n/\log n})$ calls** (plus an $O(n)$-qubit variant at $O_\varepsilon(n^{3/2+\varepsilon})$ gates).

## Why classical factoring stalls at L[1/3] and Smale's 4th problem

Attempting to break past $L_N[1/3]$ — or beat Strassen's $O(M^{1/2})$ barrier in the Shub–Smale $\tau$-conjecture — led to two structural results:

- **[Universal conservation walls](https://github.com/samuelscheit/math/blob/master/paper/non_archimedean_factoring_conservation_v2.pdf):** unifies 15 classical factoring paradigms — from algebraic number sieves and non-Archimedean lifts to lattice, proof-complexity, and tensor-network methods — under four conservation mechanisms, and proves that algebraic and multivariate sieves over $\mathbb{Z}$ are locked at **$\alpha^* = 1/3$**. That isolates superlinear Boolean circuit lower bounds for smoothness as the single remaining non-algebraic barrier. Even with $S = o(N)$ precomputed smooth-table advice (reaching **$L_N[1/3, 1.2114]$**), sub-threshold advice and multi-target batching remain locked at $\alpha^* = 1/3$.
- **[Smale's 4th problem](https://github.com/samuelscheit/math/blob/master/paper/smale_fourth_problem_tau_and_factoring_conservation_v2.pdf):** single-output threshold splitting on genus-2 Kummer surfaces breaks cofactor pollution on separated semiprimes from $O(M^{1/2})$ down to **$L_M[2/3]$**. For $k$-multiplication straight-line programs, explicit constructions set new integer-root records (32 pure-$\mathbb{Z}$ at $k=5$, 48 pure-$\mathbb{Q}$ / 60 real at $k=6$, 80/90 at $k=7$, and 120 at $k=8$), establish the compositional ceiling $C_{\mathrm{trans}}(\mathbb{Q}) = 6$, and tighten the implication from arithmetic Bombieri–Lang to $\tau$ and $\mathrm{VP} \neq \mathrm{VNP}$.

## Coming full circle: prime-root number systems

This entire exploration started with a simple observation: writing every positive integer as its vector of prime exponents turns multiplication into vector addition and exposes the binary ruler sequence $v_2(n)$ in the first column, isolated in one CPU instruction via `n & -n`.

<figure><img loading="lazy" src="/media/factoring/00-prime-ruler.svg" alt="Binary ruler sequence v2(n) for integers 1 to 16 alongside bitwise n & -n isolation for n = 12"><figcaption>Each integer's exponent of 2 traces the binary ruler sequence, isolated in one bitwise operation via n &amp; -n. Studying the +1 shift in this prime-exponent view became its own pure-math paper.</figcaption></figure>

That trick does not generalize to factoring, but pushing the prime-exponent lens as pure mathematics ([preprint](https://github.com/samuelscheit/math/blob/master/paper/primeroot_number_systems_and_26_radicals_v2.pdf), [Lean 4](https://github.com/samuelscheit/math/tree/master/lean/PrimeRoot)) produced three surprising results:

- **The 26-Radical Theorem:** two independent proofs show that **exactly 26** non-rational complex pure radicals $z$ ($z^m \in \mathbb{Q}^\times$) satisfy $(z + 1)^k \in \mathbb{Q}^\times$ — zero real, zero of degree $\ge 3$, 6 in $\mathbb{Q}(i)$, and 20 in $\mathbb{Q}(\sqrt{-3})$.
- **Uniqueness of $\mathbb{N}_{>0}$:** $\mathbb{N}_{>0}$ is the unique discrete $+1$-closed open-Viro associative submonoid of $\mathbb{R}_{\ge 1}$. Formally certified theorems in Lean 4 plus a [rational-closure extension](https://github.com/samuelscheit/math/blob/master/scratch/track-a6-round4-open-problem-61.py) unconditionally eliminate $\sqrt{2}$ and **every** rational submonoid of $\mathbb{Q}_{>0} \cap [1, \infty)$, narrowing the pure $+1$-closed free-submonoid question strictly to irrational generators in $(1, \phi)$.
- **Hydrogen-atom spectrum of $+1$:** on $\ell^2(\mathbb{N}_{>0}, n^{-\sigma})$, the $+1$-shift operator exhibits zeta-zero orthogonality and discrete **Balmer–Rydberg bound states** obeying $\lambda_k^{(\infty)}(\sigma) - 2 \sim \sigma^2/(4k^2)$.

## Verification and open frontiers

The preprints passed multi-round adversarial audits, and the companion [Lean 4 libraries](https://github.com/samuelscheit/math/tree/master/lean) build cleanly with zero `sorry` and depend strictly on standard axioms. Each library machine-checks the algebraic, combinatorial, lattice, and linear-algebraic core of its paper; external analytic number theory inputs and bit-level compilers remain at the documented interface boundaries in the LaTeX manuscripts and await human peer review.

Four clear open problems remain:

- **Worst-case deterministic factoring below $L_N[2/3]$** (and unconditional Las Vegas factoring below $L_N[1/3, 2.370]$ without zero-free strips).
- **Exact deterministic class-group structure for primes $q \ge 7$.**
- **Smoothness-free classical factoring**, isolated to superlinear Boolean circuit lower bounds for smoothness.
- **Irrational $+1$-closed free submonoids in $(1, \phi)$** in the prime-root framework.

As with my earlier post, the constructions, proofs, verification scripts, and Lean 4 formalizations were generated with AI models while I steered the search, pruned dead ends, and ran adversarial audits across sessions and model families. The [preprints](https://github.com/samuelscheit/math/blob/master/paper/README.md), the [full research log](https://github.com/samuelscheit/math/blob/master/RESEARCH_SUMMARY.md), and the [Lean 4 libraries](https://github.com/samuelscheit/math/tree/master/lean) are open for audit on GitHub — please reach out if you spot a gap.
