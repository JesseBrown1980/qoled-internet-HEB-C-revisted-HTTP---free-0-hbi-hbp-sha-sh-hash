# Pixels, tags and bonds: exact Z₂ lattice-gauge entanglement on HTTP-0

Date: 2026-12-20. Rust 1.81 native, integer only (`float_used=0`, `json=0`). Predictions were frozen at `d5fbcdc` before the module and its tests existed.

## The idea, from the metatagging repository

The [metatagging repository](https://github.com/JesseBrown1980/Metatagging-data-for-a-Quantum-universe) gives every frame two views: stable identities with their tags, and the pixels they occupy. Its correlations ("bonds", shared keys) live in the tag layer, not in the pixels between the particles.

This module makes that idea exact in the smallest gauge theory:

| Metatagging word | Here |
|---|---|
| pixel | one two-state unit per lattice link (its value depends on the gauge) |
| tag | gauge-invariant labels: plaquette flux B_p = ∏Z and the Gauss operator A_v = ∏X |
| bond | the Gauss law A_v = +1 at every site |
| frame | reversible pixel flips (star XORs), applied in superposition |

## Three states on the 8 × 8 torus (128 links)

| State | Physical meaning | Gauss law | Zero flux |
|---|---|---|---|
| deconfined | toric code, zero electric coupling | 1 | 1 |
| confined | electric vacuum, infinite electric coupling | 1 | 0 |
| pixels | all links Z = +1, no bonds | **0** | 1 |

## What is measured (receipt `Z2-ENTANGLEMENT-RECEIPT.hbp`)

**Method.**
- For a stabilizer state, the entanglement of a link region A is |A| − dim S_A bits.
- For these states that dimension is two GF(2) rank computations.

**Results.**
1. **Every region obeys S = (Gauss bonds cut by the boundary) − 1.**
   - A pixel-local count would charge one bit per cut bond.
   - The exact value is always one bit less. The missing bit is a global constraint: the product of all bonds is the identity.
2. **The Kitaev–Preskill combination keeps exactly that bit.**
   - Take a disk split into three sectors and form S_A + S_B + S_C − S_AB − S_BC − S_AC + S_ABC. Every local boundary term cancels.
   - The result is **−1 bit in the deconfined vacuum, and 0 in the confined vacuum and in the pixel state**. This holds for both disk sizes tested (R = 2 and R = 3).
   - This is the entanglement that no local pixel or tag count shows, and the matrix holds it exactly.
3. **Local indistinguishability.**
   - Inside the disk, no Wilson-loop content is readable (0), so the four global sectors look identical there.
   - A strip that wraps the torus reads one loop (1).
4. **Brute force across the whole state.**
   - The deconfined vacuum is built as a uniform superposition over the orbit of the all-zero pixel frame under reversible star flips: 8 configurations at L = 2, 256 at L = 3.
   - For each region, the integer Gram matrix G of the configurations satisfies G² = c·G exactly, so the Schmidt spectrum is flat. Its rank tr G / c is a power of two equal to 2^S.
   - All 255 regions at L = 2, and 11 regions at L = 3, agree with the GF(2) formula.

## Why this matters for the mass gap (believed, labelled)

- In a confined theory the vacuum keeps the bonds (the Gauss law holds) but loses the global bit (S_topo = 0). Correlations are short-ranged.
- Pure SU(2) Yang–Mills is expected to be confined, with a mass gap. Its vacuum should carry no global bit of this kind.
- This module shows the two limits exactly for Z₂. It does not test intermediate couplings, SU(2), or the continuum, and those stay OPEN.

## Routes and commands

| Route | Behaviour |
|---|---|
| `/ent/z2` | the deterministic receipt, computed natively on request |
| `/ent/z2/contract` | model, method and scope |

Commands:

```bash
cargo +1.81.0 run --release --locked --offline -- --z2ent-receipt
cargo +1.81.0 test --offline --locked --lib z2ent
cargo +1.81.0 test --offline --locked --test z2ent_http
```

CI (`.github/workflows/z2ent.yml`) checks the prediction pin, then runs format, Clippy, unit and socket tests on Rust 1.81. It also requires the receipt to be byte-identical across two runs and to the committed copy.

**Controls.**
- Removing one generator breaks purity.
- Duplicating a generator breaks purity.
- The pixel state fails the Gauss law.
