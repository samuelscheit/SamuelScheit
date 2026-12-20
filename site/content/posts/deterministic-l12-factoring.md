> **No impact on RSA:** Probabilistic algorithms already run in $L_N[1/3]$ (heuristically via the General Number Field Sieve, and unconditionally as of November 2026 via Google Research's [Cogentic Las Vegas algorithm](https://github.com/google-research/google-research/tree/4a7bc8ab0bc770e71a259b7966c500496b99010a/cogentic_research_papers/integer_factorization) in $L_N[1/3, 105]$), which is asymptotically much faster than $L_N[1/2]$. RSA key sizes already assume $L_N[1/3]$ factoring exists. This result is about derandomization and unconditional proofs, not cryptography.

I am a software engineer, not a number theorist, and this started as an afternoon curiosity about visualizing integers as vectors of prime exponents. It ended up producing an unconditional, effective, deterministic algorithm running in subexponential time $L_N[1/2, C]$ that factors all but an $O_A((\ln X)^{-A})$ fraction of odd balanced semiprimes $N = pq \in [X, 2X]$, for every fixed $A \ge 1$. No randomness, no Generalized Riemann Hypothesis (GRH), and no heuristic smoothness or linear-algebra assumptions are invoked.

In the unconditional deterministic setting, classical algebraic methods progressed from $O(N^{1/3})$ (Lehman, 1974) and $\tilde{O}(N^{1/4})$ (Pollard, 1974; Strassen, 1977) to $O(N^{2/9+o(1)})$ (Hittmeir, 2021), $O(N^{1/5} (\ln N)^{16/5})$ (Harvey, 2021), and $O(N^{1/5} (\ln N)^{16/5} / (\ln\ln N)^{3/5})$ (Harvey and Hittmeir, 2022). Even under GRH, deterministic class-group factoring via Schoof (1982) remains $O(N^{1/5+\varepsilon})$.

In October 2026, following unrefereed preprints from Anthropic (Claude) and OpenAI proposing a refutation of the Exponential Time Hypothesis (ETH) via deterministic #3-SAT in $2^{O(n \log\log n / \sqrt{\log n})}$ time, [Rudich and Rousseau](https://github.com/IsaacRudich/SubexponentialDeterministicFactoring) applied the crossing-contraction counting engine to obtain a Lean-checked worst-case deterministic factoring bound of $N^{o(1)} = 2^{o(n)}$ (where $n = \log_2 N$), with no quantitative rate (conjecturing $2^{O(n / \sqrt{\log n})}$ as their Conjecture 1), which beats every fixed power $N^\varepsilon$ asymptotically yet remains slower than $L_N[\alpha]$ for every $\alpha < 1$. In November 2026, Google Research's autonomous Cogentic harness (using Gemini 4) crossed the $\alpha < 1$ barrier deterministically for all composite integers $N$ with a Lean-checked worst-case bound of $O(\exp(3(\ln N)^{3/4})) = L_N[3/4, o(1)]$ ([`deterministic_factoring_l34`](https://github.com/google-research/google-research/tree/4a7bc8ab0bc770e71a259b7966c500496b99010a/cogentic_research_papers/deterministic_factoring_l34)). This preprint pushes the unconditional, effective deterministic exponent further from $\alpha = 3/4$ down to the $L_N[1/2] = 2^{O(\sqrt{n \log n})}$ class, for almost all balanced semiprimes.

**Verification scope:** A Lean 4 / Mathlib 4 formalization (`lean/`, 15 files — 13 imported library modules, `AxiomsCheck.lean`, and root `AlmostAllL12.lean` — 5,396 lines, 64 audited headline theorems, 0 `sorry`, 0 custom axioms) states Theorem 1.1 verbatim (via Mathlib's `Turing.TM2ComputableInTime`), isolates the Section 2 literature theorems as typed hypotheses (`PublishedInputs`, including an explicit 8-regular MGG operator), and machine-checks the algebraic, `ClassGroup (𝓞 K)` → reduced-form divisor extraction, CRT-involution, DFT/Fejér/Weyl, expander-walk, derandomized-squaring, trig-polynomial Parseval and Zone-2/Zone-3 circle-method assembly, PSD Loewner, and Event-$\mathcal{E}_5$ iterative row-peeling chain. The remaining unformalized analytic bridges (Zone-1 major-arc integration from Drappeau 2015 / Harper 2012–2016 plus tent-integral decay to Events $\mathcal{E}_1$–$\mathcal{E}_5$, and explicit `FinTM2` bit-level compilation of Algorithm 1) live in the LaTeX manuscript and await human peer review.

<figure><img loading="lazy" src="/media/factoring/02-complexity-ladder.svg" alt="Comparison of deterministic and probabilistic integer factorization complexities on a log scale across 256- to 2048-bit semiprimes"><figcaption>Crossing from exponential O(Nᶜ) to subexponential Lₙ[1/2] in the unconditional deterministic setting, alongside the probabilistic GNFS reference at Lₙ[1/3].</figcaption></figure>

## How a toy question led here

Every positive integer can be written as a vector of prime exponents: $12 = 2^2 \cdot 3^1$ becomes $(2, 1, 0, 0, \dots)$. In that view, multiplication turns into vector addition and GCD turns into component-wise minimum. Looking down the first column (the exponent of $2$) reveals the binary ruler sequence $v_2(n) = 0, 1, 0, 2, 0, 1, 0, 3, \dots$, which two's complement isolates in one CPU instruction via `n & -n`.

<figure><img loading="lazy" src="/media/factoring/00-prime-ruler.svg" alt="Prime-exponent matrix for integers 1 to 12 alongside the binary ruler sequence and bitwise n & -n isolation for n = 12"><figcaption>Each integer's exponent of 2 traces the binary ruler sequence, isolated in one bitwise operation via n &amp; -n.</figcaption></figure>

That raised a naive question: can `n & -n` generalize to isolate the smallest prime factor of $N$ without knowing primes beforehand? Testing formal-group and cyclotomic-polynomial candidates quickly ruled it out (`n & -n` is a radix trick exposing local characteristic, not global group order).

Stepping back to see where deterministic factoring actually stood led directly to the October 2026 ETH refutation and Rudich and Rousseau's $N^{o(1)}$ tensor-crossing paper. From there, the exploration split into three parallel fronts:

1. **Compressing the tensor network:** Shrinking the shared wire count $S$ of Rudich and Rousseau's multiplication network from $S \approx 80n$ down to $S = 2n$ using a pseudo-Mersenne CRT checkerboard, before proving sharp cut-rank lower bounds blocking $S < \sqrt{2}\,n$.
2. **Shrinking the crossing ratio $\rho$:** Building multi-fermion super-VOAs with far fewer pieces than the 1D Heisenberg VOA, before proving $\rho \ge 1/\sqrt{2}$ is unbreakable for 2-way crossings.
3. **Classical number theory:** Re-deriving a purely $\ell$-adic dual to Harvey's $O(N^{1/5})$ algorithm and then eliminating Thue's $\sqrt{\ell}$ coefficient inflation with a multi-prime exponent product tree. That yielded a practical deterministic $\tilde{O}(N^{1/6})$ algorithm (unconditional for almost all balanced semiprimes via Montgomery and Vaughan's Large Sieve; implemented in [Python](https://github.com/samuelscheit/deterministic-l12-factoring/blob/master/scratch/door-c-one-sixth-product-tree.py) and [C++20](https://github.com/samuelscheit/deterministic-l12-factoring/tree/master/scratch/open3-native-engine), factoring 64-bit safe-prime semiprimes in 107 ms in Python and 11 ms in C++20).

Over the next several hours, closing dead ends across genus-2 Jacobians, Regev's exponent lattice, Schnorr's BKZ/CVP lattices, modular forms, positive-definite hitting sets, and Bruggeman-Kuznetsov spectral bounds narrowed the search space down to one clear opening.

Proving an unconditional almost-all deterministic $L_N[1/2]$ theorem.

## Wall 1: Deterministic relation harvesting without shifted-smooth conjectures

Subexponential factoring methods harvest smooth values of a quadratic polynomial $y_x$ whose prime factors all lie below a smoothness bound $B = L_X[1/2, 1]$. With randomness, sampled values behave independently. Deterministically, stepping through a consecutive interval ($x = x_0 + 1, 2, 3, \dots$) runs into two obstructions: an irreducible $\Theta(\ln\ln X / \ln X)$ raw quadratic-residue variance floor across $N$, and binary shifted-smooth correlations ($n$ and $n + h$ simultaneously smooth), which remain unproved at the required range.

The paper replaces the consecutive interval with an explicit 2-fold sumset $\mathcal{X} = \mathcal{V}_1 + \mathcal{V}_2 \subset [0, 2L_0) \subset \mathbb{Z}$, lifted from a $\delta$-biased multiset $\mathcal{V} \subset \{0, \dots, L_0 - 1\}$ on $\mathbb{Z}/L_0\mathbb{Z}$ for a squarefree modulus $L_0 = M_1 q_0 \approx \sqrt{kX}$ (a primorial times one extra prime $q_0$, with all prime factors $\le 4(\ln X)^2$). Combining Margulis-Gabber-Galil expanders, $O(\ln\ln X)$ rounds of Rozenman-Vadhan derandomized squaring (bias $\le 1/2$), and $O(\ln(1/\delta))$-step expander walks gives $|\mathcal{V}| = L_X[1/2, O(1)]$ and Fourier bias $\delta = L_X[1/2, -260]$.

Applying Parseval over all integers $N \in [X, 2X]$ converts the harvesting variance into an $L^2(\mathbb{T})$ integral split across three frequency zones:

- **Zone 1 (major arcs $d \le Q_{\mathrm{sm}} = \lfloor(\ln X)^{60A+30}\rfloor$):** Controlled effectively by Drappeau (2015, Props. 2.2–2.3) and Harper (2012, §3.3; 2016, Major Arc Estimates 1–2), together with two integrations by parts on the tent integral $I_{r_N}(\gamma)$ to handle the folded frequency tail. Because the smooth-number major-arc estimates remain effective across $y \le x^{1/(\ln\ln x)^2}$ once at most one Landau-Page exceptional modulus $r_{\mathrm{bad}}$ is accounted for, replacing Heath-Brown's quadratic large sieve with elementary $2r$-th moments (Pólya-Vinogradov) avoids any Siegel-zero obstruction effectively for $k \le (\ln X)^2$ and seed $\ell_0 \le \exp((\ln X)^{1/3})$.
- **Zone 2 (intermediate arcs $Q_{\mathrm{sm}} < d \le 2Q_2$):** Controlled by Hölder's inequality with exponents $(3/2, 3)$, pairing Harper's $L^3$ restriction estimate (`arXiv:1408.1662`, Thm. 2) with the convergent Gauss-sum $L^6$ integral $\sum_{d > Q_{\mathrm{sm}}} \varphi(d) / d^3 \ll Q_{\mathrm{sm}}^{-1}$.
- **Zone 3 (minor arcs $q > Q_2 = L_X[1/2, 100]$):** Controlled by Parseval and an elementary bilinear Weyl bound for $\delta$-biased sumsets proved via a dyadic Fejér positive-definite majorant.

**Why averaging over all $N$ covers almost all balanced semiprimes:** By the Prime Number Theorem, odd balanced semiprimes $N = pq \in [X, 2X]$ have density $\asymp 1 / (\ln X)^2$. Bounding the failure rate over _all_ $N \in [X, 2X]$ by $O((\ln X)^{-(A+2)})$ via Chebyshev's inequality forces at most $O((\ln X)^{-A})$ of balanced semiprimes to fail, without any prime-pair hypotheses.

<figure><img loading="lazy" src="/media/factoring/03a-wall1-sumset-zones.svg" alt="Spatial comparison of consecutive sieving versus the 2-fold expander sumset V1 + V2 and the Three-Zone Circle Method frequency partition"><figcaption>Replacing consecutive sieving with a 2-fold δ-biased primorial sumset spreads samples evenly across √X and pushes all variance into three unconditionally controlled frequency zones.</figcaption></figure>

## Wall 2: Bypassing the 𝔽₂ parity wall via odd-part powering

In Dixon's method, the Quadratic Sieve, and classical $\mathbb{F}_2$ class-group algorithms, combining smooth relations modulo $2$ produces a congruence $X^2 \equiv Y^2 \pmod N$. With randomness, each independent kernel vector splits $N$ with probability at least $1/2$. Deterministically, the secret joint sign vector mod $p$ and mod $q$ can lie in the column span of the relation matrix, trapping every $\mathbb{F}_2$ kernel vector in the trivial congruence $X \equiv \pm Y \pmod N$.

The paper sidesteps $\mathbb{F}_2$ linear algebra entirely by working in the imaginary quadratic class group $\operatorname{Cl}(-kN)$ with an explicit multiplier $k \le (\ln X)^2$ chosen so that the Rédei 4-rank of $\operatorname{Cl}(-kN)$ is zero. Having 4-rank zero is essential: it rules out elements of order $4$ and guarantees the canonical direct-product split

$$\operatorname{Cl}(-kN) \;\cong\; \operatorname{Cl}(-kN)[2] \times \operatorname{Cl}(-kN)_{\mathrm{odd}},$$

where the 2-torsion subgroup $\operatorname{Cl}(-kN)[2]$ encodes the prime factors $p$ and $q$.

Given a splitting seed prime $\ell_0 \le \exp((\ln X)^{1/3})$ whose ideal class $[\mathfrak{p}_{\ell_0}]$ projects to $[\mathfrak{p}_p]$ or $[\mathfrak{p}_q]$ in $\operatorname{Cl}(-kN)[2]$, the algorithm solves the **rational** linear system

$$R_{\mathrm{distinct}}^{\top} w = D \, e_{\ell_0}$$

over $\mathbb{Z}$ for a positive integer denominator $D$. Two facts keep this inside subexponential time and guarantee a split:

1. **Hadamard size control:** Because $R_{\mathrm{distinct}}$ has $M = L_X[1/2, 1]$ columns with $O(\ln X)$-sized entries, Hadamard's inequality bounds $\log_2 |D| = O(M \ln M) = L_X[1/2, 1 + o(1)]$. Binary ideal exponentiation therefore stays inside $L_X[1/2]$.
2. **Odd-part projection:** Writing $D_{\mathrm{odd}} = D / 2^{v_2(D)}$ strips every factor of $2$ from $D$. Since $[\mathfrak{p}_{\ell_0}]^D = [1]$, raising $[\mathfrak{p}_{\ell_0}]$ to $D_{\mathrm{odd}}$ annihilates the odd Sylow component while fixing every element of order $2$. Thus $[\mathfrak{p}_{\ell_0}]^{D_{\mathrm{odd}}} \in \{[\mathfrak{p}_p], [\mathfrak{p}_q]\}$, recovering a non-trivial factor of $N$ deterministically even if all $\mathbb{F}_2$ kernel vectors fail.

Splitting $N$ therefore reduces completely to the factor-blind rational membership condition $e_{\ell_0} \in \operatorname{rowspan}_{\mathbb{Q}}(R_{\mathrm{distinct}})$.

<figure><img loading="lazy" src="/media/factoring/03b-wall2-classgroup-projection.svg" alt="2D projection diagram of Cl(-kN) splitting into 2-torsion and odd Sylow components, showing odd-part powering landing on [p_p]"><figcaption>With Rédei 4-rank zero, Cl(−kN) decomposes into 2-torsion times odd-order classes. Powering the seed ideal by D_odd projects directly onto [𝔭_p] or [𝔭_q].</figcaption></figure>

## Wall 3: Diagonal deficiency, CRT involution, and iterative row-peeling

Certifying $e_{\ell_0} \in \operatorname{rowspan}_{\mathbb{Q}}(R_{\mathrm{distinct}})$ requires showing that the harvested relation matrix has full rank on a principal submatrix containing $\ell_0$. Two natural shortcuts fail unconditionally (both are documented with explicit counterexamples in Section 7 of the preprint):

- **Direct union bounds fail:** Smooth-number error terms of size $B^{-c}$ ($c < 1$) cannot beat $1 / \pi(B)$ across all $M \approx \pi(B)$ factor-base primes, and higher moments ($r \ge 2$) leave an empty Hausdorff-Young / Harper $L^p$ restriction window.
- **Gram-only conditioning fails:** Controlling $H_{\ell_0, \ell_0} = 1$ and $\|H_{\mathrm{off}}\|_F \to 0$ is insufficient; a single rank-1 bad column can collapse the Schur complement and exclude $e_{\ell_0}$ from $\operatorname{rowspan}_{\mathbb{Q}}(R)$.

The closure uses the exact symmetry of the norm polynomial

$$y_x = x^2 + x + \frac{1 + kN}{4}.$$

Under the Chinese Remainder Theorem involution $x \mapsto -1 - x$, the integer norm $y_x$ is fixed while the signed prime-ideal indicator $\tau_p(x) \in \{-1, +1\}$ (distinguishing $\mathfrak{p}_p$ from its conjugate $\bar{\mathfrak{p}}_p$, including at $p = 2$) flips sign: $\tau_p(-1 - x) = -\tau_p(x)$.

In the normalized weighted Gram matrix $H = D^{-1/2} R^{\top} W R D^{-1/2}$, the diagonal entries depend on $\tau_p(x)^2 = +1$ and survive intact, whereas every off-diagonal entry depends on $\tau_p(x)\tau_q(x)$, whose major-arc sums cancel identically across the paired roots mod $p$ and mod $q$. Summing the centered co-occurrence variance across all $M^2$ prime pairs collapses the weight factor from $M^2 = L_X[1/2, 2]$ down to $(\sum_{p \le B} w_p)^2 \asymp u^2 = O(\ln X / \ln\ln X)$ (where $w_p \asymp p^{-\alpha}$ are the squared-valuation prime weights).

From there, monotone iterative row-peeling removes every relation row touching a misbehaving prime in a growing set $T_r$. The weight of newly deficient primes contracts geometrically as $W(B_{r+1}) \le \frac{1}{10} W(T_r)$, halting with total removed weight $W(S_{\mathrm{final}}) \le \frac{10}{9} W(S_0) < W(\mathcal{L}_{\mathrm{valid}})$. Exact positive-semidefinite Loewner dominance

$$0 \preceq P(S_{\mathrm{final}}) \preceq \sum_{q \in S_{\mathrm{final}}} P^{(q)} \quad\Longrightarrow\quad H^{\mathrm{pruned}}_{G_{\mathrm{final}}, G_{\mathrm{final}}} \succeq \frac{1}{12} I \succ 0$$

then forces $e_{\ell_0} \in \operatorname{rowspan}_{\mathbb{Q}}(R_{\mathrm{pruned}})$ for at least one valid seed $\ell_0 \in \mathcal{L}_{\mathrm{valid}} \cap G_{\mathrm{final}}$.

<figure><img loading="lazy" src="/media/factoring/03c-wall3-involution-peeling.svg" alt="Symmetric parabola y_x = x^2 + x + (1+kN)/4 showing paired roots with opposite signs alongside a 7x7 Gram matrix peeling down to a 5x5 full-rank core"><figcaption>Left: x ↦ −1 − x fixes yₓ while flipping τ_p(x), preserving diagonal τ_p² = +1 and cancelling off-diagonal major arcs. Right: geometric row-peeling isolates a strictly positive-definite core.</figcaption></figure>

<details class="method-note">
<summary>Formal verification &amp; referee audit summary</summary>

- **Lean 4 / Mathlib 4 formalization (`lean/`, Lean 4.37.1):** 15 files (5,396 lines total; 5,311 lines across 13 imported library modules: `Basic`, `TM2Complexity`, `PublishedInputs`, `ClassGroupBridge`, `MainTheorem`, `SeedSelection`, `Harvester`, `WeylMinorArcs`, `CRTAndGauss`, `ThreeZoneCircle`, `CircleMethodAssembly`, `PeelingLoewner`, `EndToEndSplitting`, plus `AxiomsCheck` and root `AlmostAllL12`). Builds cleanly with 0 errors, 0 code/linter warnings, 0 `sorry`, and 0 custom axioms; 88 proved `theorem`/`lemma` declarations, with all 64 headline theorems audited via `#print axioms` to depend strictly on `[propext, Classical.choice, Quot.sound]`.
- **Analytic audit:** Verbatim checks against the arXiv TeX sources of Drappeau `1302.4318` (Props. 2.2–2.3), Harper `1208.5992` (§3.3), and Harper `1408.1662` (Thm. 2 & Appendix) confirmed effective constants across $y \le x^{1/(\ln\ln x)^2}$ at $B = L_X[1/2, 1]$, alongside numerical checks on Zone-2 even moduli, Rédei 4-rank distributions, PSD Loewner inequalities, and sub-critical peeling.

</details>

## Where the technique stops

Probing natural extensions of the same framework exposed three sharp boundaries:

- **Exact $\operatorname{Cl}(-D)$ structure and $\mathbb{F}_p^*$ discrete log in $L[1/2]$:** The framework yields an unconditional generating set and a deterministic self-certificate for the class number $h(-D)$, but proving exact index $I = 1$ without a PSD order hits a mod-$q$ hyperplane wall.
- **Almost-all deterministic $L_N[1/3]$ (GNFS):** 2D Diophantine locking kills far minor arcs unconditionally, but end-to-end $L_N[1/3]$ factoring runs into an intrinsic $\mathbb{F}_2$ parity wall because $p$ and $q$ are unramified in the cubic number field and odd-part powering becomes trivial on $K^\times / K^{\times 2}$.
- **Worst-case deterministic $L_N[1/2]$ (and worst-case $\tilde{O}(N^{1/6})$ product-tree):** While Cogentic's November 2026 algorithm achieves worst-case deterministic $L_N[3/4, o(1)]$, pushing either this $L_N[1/2]$ class-group method or the practical $\tilde{O}(N^{1/6})$ product-tree algorithm from almost-all to worst-case remains open (the latter reduces to non-$\ell^2$-decoupled bilinear Kloosterman cancellation at $D = p^{1/3}$, where standard Bruggeman-Kuznetsov and Deshouillers-Iwaniec bounds stall).

## Working with two model families (and OpenAI's policy wall)

As in [Rudich and Rousseau's Lean 4 subexponential factoring proof](https://github.com/IsaacRudich/SubexponentialDeterministicFactoring), the mathematical constructions, verification code, and Lean 4 formalization here were generated by AI models while I directed the search, pruned branches, and audited the statements.

Two practical observations stood out from running multiple model families side by side:

- **OpenAI's refusal policy vs. Google Antigravity:** Google Antigravity (`gemini-4-neon`) orchestrated the exploration, ran verification code, proved the theorems, wrote the Lean 4 formalization, and compiled the LaTeX manuscript without refusing once. OpenAI's `gpt-6.3-astra`, by contrast, refused repeatedly citing RSA cryptanalysis restrictions, even on completely classical analytic number theory questions about smooth (friable) integers in arithmetic progressions. Blocking open-science research on a deterministic $L_N[1/2]$ problem that poses zero threat to RSA is an overbroad policy failure. Only when stripped down to isolated complexity or linear-algebra subproblems did `gpt-6.3-astra` engage, where it was genuinely useful for finding obstructions and explicit counterexamples.
- **Human steering vs. "infinite" compute:** With a finite personal token budget, human steering is mostly about pruning dead branches early and pitting models against each other so neither can fool itself. Frontier AI labs, which effectively have infinite tokens, can brute-force the same tree by branching every direction simultaneously in a far more token-inefficient way (as Google Research demonstrated with its autonomous Cogentic harness running Gemini 4 end-to-end with zero human interaction on both `deterministic_factoring_l34` and `integer_factorization`).

If you work in analytic number theory or formal verification and spot a gap in the analytic number theory steps (specifically the Drappeau 2015 / Harper 2012–2016 smooth-number interface or the Zone-1 / Zone-2 circle-method bounds), please reach out. The [preprint PDF](https://github.com/samuelscheit/deterministic-l12-factoring/blob/master/paper/almost_all_deterministic_l12_factoring.pdf) and the [Lean 4 proof and verification scripts](https://github.com/samuelscheit/deterministic-l12-factoring) are open for audit.
