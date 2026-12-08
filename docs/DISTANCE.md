# Minimum Hamming Distance of `HypercubeGldpc`

For all seven standard configurations of [`HypercubeGldpc`](../src/gldpc.rs) (`Rate3_8` at `n = 256, 512, 1024, 2048` and `Rate1_2` at `n = 512, 1024, 2048`), every nonzero codeword has **even Hamming weight** and satisfies **$d_{\min} \ge 24$**.

Stronger exact values and lower bounds come from two exhaustive codeword searches, each checked against brute force on toy codes and with every codeword found re-verified by `is_valid_codeword`: subset-nullspace enumeration ([`examples/gldpc_distance.rs`](../examples/gldpc_distance.rs)) and branch-and-bound ([`examples/gldpc_codeword_search.rs`](../examples/gldpc_codeword_search.rs)). Both give the same spectrum at `(256, 97)` up to weight 30, including the same weight-24 codeword.

| Rate | `(n, k)` | `d_min` | Exact low-weight spectrum (`A_w`) | Method & runtime |
| :--- | :--- | :---: | :--- | :--- |
| `3/8` | `(256, 97)` | **`= 24`** | `A₂₄ = 1, A₂₆ = 0, A₂₈ = 2, A₃₀ = 10, A₃₂ = 71, A₃₄ = 246` | Subset-nullspace (`r = 8`, `0.05 s`) |
| `3/8` | `(512, 193)` | **`= 44`** | `A₄₄ = 1, A₄₆ = 2` (none `≤ 42`) | Subset-nullspace (`r = 11`, `25.0 s`) |
| `1/2` | `(512, 257)` | **`= 28`** | `A₂₈ = 2, A₃₀ = 4, A₃₂ = 157, A₃₄ = 470` (none `≤ 26`) | Subset-nullspace (`r = 8`, `2.2 s`) |
| `3/8` | `(1024, 385)` | **`≥ 34`** | none `≤ 32` | Branch-and-bound (`62 s`) |
| `1/2` | `(1024, 513)` | **`≥ 32`** | none `≤ 30` | Subset-nullspace (`r = 7`, `24.2 s`) |
| `3/8` | `(2048, 769)` | **`≥ 34`** | none `≤ 32` | Branch-and-bound (`39 s`) |
| `1/2` | `(2048, 1025)` | **`≥ 30`** | none `≤ 28` | Branch-and-bound (`359 s`) |

*(The `d_min ≥ 24` proof for all seven codes runs in `< 0.8 s` as a debug unit test, `cargo test d_min_at_least_24`. Search times are single runs on 8–12 threads of an Apple M3 Pro. Weights are even, so "none `≤ W`" with even `W` means `d_min ≥ W + 2`. The `≥` rows are search-depth limits, not evidence that `d_min` stops growing with `n`.)*

---

## 1. Graph model and Tanner girth

Each codeword bit sits in exactly two component codes: one Group-A cube $a \in V_A$ and one Group-B cube $b \in V_B$. So `HypercubeGldpc` is a two-sided Tanner/GLD code (Boutros, Pothier & Zémor, 1999; Tanner, 1981) on the bipartite **cube-to-cube edge graph** $G = (V_A \cup V_B, E)$ where each codeword bit is an edge $e = (a, b) \in E$ ($|E| = n$):

- Every $a \in V_A$ enforces $C_A = \mathrm{RM}(2, 4) = (16, 11, 4)$ ($|V_A| = n/16$, degree $d_A = 16$).
- Every $b \in V_B$ enforces $C_B = \mathrm{RM}(2, 4)$ (`Rate3_8`, $|V_B| = n/16$, $d_B = 16$) or $\mathrm{RM}(3, 5) = (32, 26, 4)$ (`Rate1_2`, $|V_B| = n/32$, $d_B = 32$).
- Because every component is an extended Hamming code:
  1. Every nonzero local codeword has **even weight ≥ 4** ($d_0 = 4$).
  2. A weight-4 vector is a local codeword **iff** its 4 local indices XOR to zero ($i_1 \oplus i_2 \oplus i_3 \oplus i_4 = 0$).

**Note on girth conventions:** Lemma 1 proves that $G$ is a **simple** bipartite graph (no parallel edges between the same $(a, b)$ pair). In the **generalized bit-check Tanner graph** (degree-2 variable nodes on one side, component check nodes on the other), each edge of $G$ is subdivided into two edges, so a 4-cycle in $G$ (which exists in $K_{16,16}$ at `(256, 97)` and $K_{32,16}$ at `(512, 257)`) corresponds to a **Tanner girth of 8** (`≥ 6`, because no two variable bits share both their A-cube and B-cube).

---

## 2. Lemma 1 — Simplicity of $G$

**Claim:** For all seven standard `(n, rate)` configurations, no two codeword bits share both their A-cube and their B-cube.

**Proof:**
- **`Rate3_8`** ([`make_girth6_perm_16`](../src/gldpc.rs), $n_A = n/16 \ge 16$, $k = \lfloor \log_2 n_A \rfloor \ge 4$): for a fixed $b$, as $y$ runs over $0..15$, $s = y^{-1}$ in $\mathrm{GF}(16)$ (with $0^{-1} = 0$) and $s \oplus 1$ are bijections on $0..15$. Because $2^k \ge 16$, $(s \oplus 1)^{-1} \in \mathrm{GF}(2^k)$ takes 16 distinct values in $\{0, \dots, n_A - 1\}$, so $a = (b + \text{step}) \bmod n_A$ visits **16 distinct A-cubes**.
- **`Rate1_2`** ([`make_girth6_perm_16_32`](../src/gldpc.rs), $n_B = n/32 \ge 16$, $n_A = 2 n_B$, $k_h = \lfloor \log_2 n_B \rfloor \ge 4$): as $y$ runs over $0..31$, $s = y^{-1}$ in $\mathrm{GF}(32)$ is a bijection; splitting $s = 2t + p$ ($t \in 0..15$, $p \in \{0, 1\}$), $u = (t \oplus 1)^{-1} \in \mathrm{GF}(2^{k_h})$ takes 16 distinct values in $\{0, \dots, n_B - 1\}$, so $\text{step} = 2u + p$ takes 32 distinct values in $\{0, \dots, n_A - 1\}$ and $a = (2b + \text{step}) \bmod n_A$ visits **32 distinct A-cubes**. $\square$

---

## 3. Theorem 1 — Pen-and-paper lower bound: $d_{\min} \ge 16$, even, and $w \notin \{18, 22\}$

Let $c \in \mathcal{C} \setminus \{0\}$ have support $S \subseteq E$, weight $w = |S|$, and induced bipartite subgraph $H = (A_S \cup B_S, S)$. Every active component carries a nonzero extended-Hamming codeword, so $\deg_H(v) \in \{4, 6, 8, \dots\}$ for all $v \in A_S \cup B_S$.

1. **Even weight and $w \ge 16$** (the classical Tanner 1981 / Sipser–Spielman 1996 / Zémor 2001 support-subgraph bound, giving $d_0^2 = 16$):
   $w = \sum_{a \in A_S} \deg_H(a)$ is a sum of even integers, so $w$ is **even**. Any $a_0 \in A_S$ has $\deg_H(a_0) \ge 4$ incident edges to distinct B-cubes (Lemma 1), so $|B_S| \ge 4$ and $w = \sum_{b \in B_S} \deg_H(b) \ge 4 |B_S| \ge 16$. Symmetrically $|A_S| \ge 4$, and simplicity bounds $\deg_H(a) \le |B_S|$, $\deg_H(b) \le |A_S|$, $|S| \le |A_S| \cdot |B_S|$.
2. **Case $w = 16$:** The only partition of $16$ into $\ge 4$ even parts $\ge 4$ is $(4, 4, 4, 4)$, forcing $|A_S| = |B_S| = 4$ and $|S| = 16 = 4 \times 4$: **$H$ must be $K_{4,4}$**.
3. **Case $w = 18$ (impossible):** The only partition of $18$ into $\ge 4$ even parts $\ge 4$ is $(6, 4, 4, 4)$, forcing $|A_S| = |B_S| = 4$, which has at most $4 \times 4 = 16 < 18$ edges in a simple bipartite graph. Contradiction.
4. **Case $w = 20$:**
   - $|A_S| = 4 \implies \deg_H(b) = 4$ for every $b \in B_S \implies |B_S| = 5$. Then $\deg_H(a) \le |B_S| = 5 \implies \deg_H(a) = 4$ for every $a \in A_S \implies w = 16 < 20$, contradiction.
   - Symmetrically $|B_S| \ne 4$, and $|A_S|, |B_S| \le \lfloor 20/4 \rfloor = 5$.
   - Hence $|A_S| = |B_S| = 5$ with degree sequence $(4, 4, 4, 4, 4)$ on both sides: **$H$ must be $K_{5,5} \setminus M_5$** ($K_{5,5}$ minus a perfect matching).
5. **Case $w = 22$ (impossible):** $|A_S| = 4 \implies 4 \mid 22$ (false); $|A_S| \ge 6 \implies w \ge 24$. Thus $|A_S| = |B_S| = 5$, forcing degree sequence $(6, 4, 4, 4, 4)$ on $5 + 5$ vertices, contradicting $\max \deg_H \le 5$. $\square$

---

## 4. Theorem 2 — Exhaustive elimination of $w = 16$ and $w = 20$ ($\implies d_{\min} \ge 24$)

Because Theorem 1 leaves only $K_{4,4}$ ($w = 16$) and $K_{5,5} \setminus M_5$ ($w = 20$), every local codeword on both sides of such a subgraph must have weight 4 (`140` per `RM(2, 4)` cube, `1,240` per `RM(3, 5)` cube). Enumerating every weight-4 codeword of every B-cube and checking Group-A parity eliminates every candidate across all seven codes (`examples/gldpc_distance.rs -- prove24`):

| Rate | `(n, k)` | Distinct B w=4 A-quads | Max B-cubes on one quad | $K_{4,4}$ cands ($\ge 4$ Bs) | **Exact $w = 16$** | $K_{5,5} \setminus M_5$ 5-set cands | **Exact $w = 20$** | Proved bound |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: | :---: |
| `3/8` | `(256, 97)` | 1,288 | 5 | 112 | **0** | 640 | **0** | **`≥ 24`** |
| `3/8` | `(512, 193)` | 4,272 | 2 | 0 | **0** | 0 | **0** | **`≥ 24`** |
| `3/8` | `(1024, 385)` | 8,832 | 2 | 0 | **0** | 0 | **0** | **`≥ 24`** |
| `3/8` | `(2048, 769)` | 17,920 | 1 | 0 | **0** | 0 | **0** | **`≥ 24`** |
| `1/2` | `(512, 257)` | 15,220 | 4 | 68 | **0** | 1,728 | **0** | **`≥ 24`** |
| `1/2` | `(1024, 513)` | 38,704 | 2 | 0 | **0** | 0 | **0** | **`≥ 24`** |
| `1/2` | `(2048, 1025)` | 78,752 | 3 | 0 | **0** | 0 | **0** | **`≥ 24`** |

- For `Rate3_8` (`n ≥ 512`) and `Rate1_2` (`n ≥ 1024`), the Group-B `GF(16)`/`GF(32)` inversion alone leaves zero $K_{4,4}$ or $K_{5,5} \setminus M_5$ B-candidates before Group A is even checked.
- At `(256, 97)` (whose cube-to-cube graph is $K_{16,16}$) and `(512, 257)` ($K_{32,16}$), the Group-A Möbius twist eliminates all remaining candidates (`112`, `640`, `68`, `1,728` all drop to `0`).

---

## 5. Spectral bound note & comparison to product codes

- **Product-code framing (Lentmaier, Liva, Paolini & Fettweis, 2010):** At `(256, 97)` and `(512, 257)`, $G$ is $K_{16,16}$ and $K_{32,16}$ — the exact underlying cube graph of two-dimensional extended-Hamming product codes $\mathrm{eH}(16, 11)^2 = (256, 121, 16)$ and $\mathrm{eH}(32, 26) \times \mathrm{eH}(16, 11) = (512, 286, 16)$. Twisting the local labelings breaks the "checks-on-checks" redundancy and trades rate for minimum distance: `(256, 121, 16) → (256, 97, 24)` (`1.5×`) and `(512, 286, 16) → (512, 257, 28)` (`1.75×`).
- **Why spectral expansion bounds do not apply here:** Applying the Expander Mixing Lemma to the $(d_A, d_B)$-biregular biadjacency matrix gives the Tanner / Janwa–Lal lower bound $d_{\min} \ge n \cdot d_0(d_0 - \sigma_2)/(d_A d_B)$, which is positive only when $\sigma_2 < d_0 = 4$. By the Alon–Boppana / Feng–Li bound, large $(16, 16)$ and $(16, 32)$ biregular graphs have $\sigma_2 \gtrsim 2\sqrt{15} \approx 7.75$ and $\sqrt{15} + \sqrt{31} \approx 9.44 > 4$.

---

## 6. What the distance does and does not guarantee

- **Hard-decision detection is guaranteed:** any error pattern of weight $< d_{\min}$ (up to 23 bits for every configuration) cannot turn one codeword into another, so a decoder that only accepts the received hard decisions when they form a codeword never misses such a pattern.
- **Soft decoding near WER $10^{-4}$ is not covered by the distance alone.** The channel then flips about 25–290 bits per word, far more than $d_{\min}/2$, so no radius or distance-based acceptance test can certify the output without rejecting almost every correct decode. A union bound for a threshold test needs the full weight spectrum, and the searches give only its lowest few weights, for the smaller codes.
- **What is measured instead:** at WER $10^{-4}$, each rate-1/2 code had 0 undetected errors in 200,000 failures, an undetected share of failures below $1.5 \times 10^{-5}$ at 95% confidence (CRC-16 passes $2^{-16} \approx 1.53 \times 10^{-5}$). See [Undetected errors](RESULTS.md#undetected-errors-gldpc).
- **At `(256, 97)` the known spectrum gives an estimate below Monte Carlo's reach:** importance sampling toward all 330 codewords of weight $\le 34$ puts the decoder's undetected rate at about $5.9 \times 10^{-10}$ per word at 3.49 dB, about $6 \times 10^{-6}$ per failure. That is 5× the ML pairwise sum, and three quarters of it comes from the single weight-24 codeword.

---

## Reproducing

```sh
cargo test d_min_at_least_24
cargo run --release --example gldpc_distance -- selftest
cargo run --release --example gldpc_distance -- prove24
cargo run --release --example gldpc_distance -- search 3/8 256 34
cargo run --release --example gldpc_distance -- search 1/2 512 34
cargo run --release --example gldpc_distance -- search 3/8 512 46
cargo run --release --example gldpc_distance -- search 1/2 1024 30
cargo run --release --example gldpc_codeword_search -- toy
cargo run --release --example gldpc_codeword_search -- 1024 3/8 32
cargo run --release --example gldpc_codeword_search -- 2048 3/8 32
cargo run --release --example gldpc_codeword_search -- 2048 1/2 28
```
