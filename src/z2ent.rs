//! Pixels, tags and bonds: exact Z2 lattice-gauge entanglement on HTTP-0.
//!
//! Pixels are link values on an L x L torus (one two-state unit per link).
//! Tags are the gauge-invariant labels: plaquette flux B_p (product of Z on
//! the four links of a plaquette) and the Gauss operator A_v (product of X on
//! the four links of a star). Bonds are the Gauss law A_v = +1.
//!
//! Three states are compared, all exactly, all in integers:
//!   * the deconfined vacuum (toric code, zero electric coupling): stabilized
//!     by every A_v and B_p and the two Wilson loops;
//!   * the confined vacuum (infinite electric coupling): X = +1 on every link;
//!   * the pixel product state (all links Z = +1), which has no bonds.
//!
//! For a stabilizer state the entanglement of a link region A in bits is
//! |A| - dim S_A, where S_A is the subgroup supported inside A. For these CSS
//! states S_A splits into its X and Z parts, each a GF(2) rank computation.
//! The Kitaev-Preskill combination of three sectors of a disk cancels every
//! local boundary contribution; whatever remains is invisible to any local
//! pixel or tag count. A brute-force state vector built by reversible pixel
//! flips (star XORs in superposition) cross-checks every formula at L = 2, 3.
//! No floating point, no JSON, no external dependency.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;

pub type Mask = u128;
pub const MAX_L: usize = 8;

/// The periodic square lattice: link masks for stars, plaquettes and loops.
pub struct Lattice {
    pub l: usize,
    pub n: usize,
    pub stars: Vec<Mask>,
    pub plaqs: Vec<Mask>,
    pub loop_x: Mask,
    pub loop_y: Mask,
    /// Doubled link midpoints (integers).
    pub mid2: Vec<(i64, i64)>,
}

impl Lattice {
    #[must_use]
    pub fn new(l: usize) -> Option<Self> {
        if !(2..=MAX_L).contains(&l) {
            return None;
        }
        let n = 2 * l * l;
        let wrap = |a: isize| -> usize { a.rem_euclid(l as isize) as usize };
        let h = |x: isize, y: isize| -> usize { 2 * (wrap(y) * l + wrap(x)) };
        let v = |x: isize, y: isize| -> usize { 2 * (wrap(y) * l + wrap(x)) + 1 };
        let bit = |i: usize| -> Mask { 1u128 << i };
        let mut stars = Vec::with_capacity(l * l);
        let mut plaqs = Vec::with_capacity(l * l);
        for y in 0..l as isize {
            for x in 0..l as isize {
                stars.push(bit(h(x, y)) | bit(h(x - 1, y)) | bit(v(x, y)) | bit(v(x, y - 1)));
                plaqs.push(bit(h(x, y)) | bit(v(x + 1, y)) | bit(h(x, y + 1)) | bit(v(x, y)));
            }
        }
        let mut loop_x = 0;
        let mut loop_y = 0;
        for t in 0..l as isize {
            loop_x |= bit(h(t, 0));
            loop_y |= bit(v(0, t));
        }
        let mut mid2 = vec![(0, 0); n];
        for y in 0..l {
            for x in 0..l {
                mid2[h(x as isize, y as isize)] = (2 * x as i64 + 1, 2 * y as i64);
                mid2[v(x as isize, y as isize)] = (2 * x as i64, 2 * y as i64 + 1);
            }
        }
        Some(Self {
            l,
            n,
            stars,
            plaqs,
            loop_x,
            loop_y,
            mid2,
        })
    }

    #[must_use]
    pub fn full(&self) -> Mask {
        if self.n == 128 {
            Mask::MAX
        } else {
            (1u128 << self.n) - 1
        }
    }

    /// Number of Gauss bonds (stars) cut by the boundary of a region.
    #[must_use]
    pub fn cut_stars(&self, region: Mask) -> usize {
        let comp = self.full() ^ region;
        self.stars
            .iter()
            .filter(|&&s| s & region != 0 && s & comp != 0)
            .count()
    }
}

/// GF(2) rank of a set of bit vectors.
#[must_use]
pub fn gf2_rank(vecs: &[Mask]) -> usize {
    let mut basis: [Mask; 128] = [0; 128];
    let mut rank = 0;
    for &w0 in vecs {
        let mut w = w0;
        while w != 0 {
            let top = 127 - w.leading_zeros() as usize;
            if basis[top] == 0 {
                basis[top] = w;
                rank += 1;
                break;
            }
            w ^= basis[top];
        }
    }
    rank
}

/// A CSS stabilizer state: independent X-type and Z-type generators.
pub struct Css {
    pub n: usize,
    pub full: Mask,
    pub x_gens: Vec<Mask>,
    pub z_gens: Vec<Mask>,
}

impl Css {
    /// Deconfined vacuum: all stars but one, all plaquettes but one, two Wilson loops.
    #[must_use]
    pub fn toric(lat: &Lattice) -> Self {
        let mut z = lat.plaqs[..lat.plaqs.len() - 1].to_vec();
        z.push(lat.loop_x);
        z.push(lat.loop_y);
        Self {
            n: lat.n,
            full: lat.full(),
            x_gens: lat.stars[..lat.stars.len() - 1].to_vec(),
            z_gens: z,
        }
    }

    /// Confined (electric) vacuum: X = +1 on every link.
    #[must_use]
    pub fn electric(lat: &Lattice) -> Self {
        Self {
            n: lat.n,
            full: lat.full(),
            x_gens: (0..lat.n).map(|i| 1u128 << i).collect(),
            z_gens: Vec::new(),
        }
    }

    /// Pixel product state: Z = +1 on every link (no bonds).
    #[must_use]
    pub fn pixels(lat: &Lattice) -> Self {
        Self {
            n: lat.n,
            full: lat.full(),
            x_gens: Vec::new(),
            z_gens: (0..lat.n).map(|i| 1u128 << i).collect(),
        }
    }

    #[must_use]
    pub fn is_pure(&self) -> bool {
        gf2_rank(&self.x_gens) == self.x_gens.len()
            && gf2_rank(&self.z_gens) == self.z_gens.len()
            && self.x_gens.len() + self.z_gens.len() == self.n
    }

    fn in_span(gens: &[Mask], m: Mask) -> bool {
        let mut with = gens.to_vec();
        with.push(m);
        gf2_rank(&with) == gf2_rank(gens)
    }

    /// Gauss law: every star operator lies in the X part of the stabilizer.
    #[must_use]
    pub fn gauss_law(&self, lat: &Lattice) -> bool {
        lat.stars.iter().all(|&s| Self::in_span(&self.x_gens, s))
    }

    /// Zero flux: every plaquette operator lies in the Z part.
    #[must_use]
    pub fn zero_flux(&self, lat: &Lattice) -> bool {
        lat.plaqs.iter().all(|&p| Self::in_span(&self.z_gens, p))
    }

    fn inside(gens: &[Mask], comp: Mask) -> usize {
        let restricted: Vec<Mask> = gens.iter().map(|&g| g & comp).collect();
        gens.len() - gf2_rank(&restricted)
    }

    /// Entanglement entropy of a link region, in bits: |A| - dim S_A.
    #[must_use]
    pub fn entropy_bits(&self, region: Mask) -> usize {
        let comp = self.full ^ region;
        region.count_ones() as usize
            - Self::inside(&self.x_gens, comp)
            - Self::inside(&self.z_gens, comp)
    }
}

/// Three sectors of a disk of radius r (lattice units) around the plaquette
/// centre nearest the middle, split by integer rays (0,1), (-7,-4), (7,-4).
#[must_use]
pub fn kp_regions(lat: &Lattice, r: i64) -> [Mask; 3] {
    let c = lat.l as i64 + 1; // doubled coordinate of a plaquette centre
    let rays = [(0i64, 1i64), (-7, -4), (7, -4)];
    let cross = |a: (i64, i64), b: (i64, i64)| a.0 * b.1 - a.1 * b.0;
    let mut out = [0u128; 3];
    for (link, &(px, py)) in lat.mid2.iter().enumerate() {
        let d = (px - c, py - c);
        if d.0 * d.0 + d.1 * d.1 > 4 * r * r {
            continue;
        }
        let mut sector = 0;
        for k in 0..3 {
            let (a, b) = (rays[k], rays[(k + 1) % 3]);
            if cross(a, d) >= 0 && cross(d, b) > 0 {
                sector = k;
                break;
            }
        }
        out[sector] |= 1u128 << link;
    }
    out
}

/// Kitaev-Preskill combination; returns the seven entropies and S_topo.
#[must_use]
pub fn topological_bits(state: &Css, r: &[Mask; 3]) -> ([usize; 7], i64) {
    let (a, b, c) = (r[0], r[1], r[2]);
    let s = [
        state.entropy_bits(a),
        state.entropy_bits(b),
        state.entropy_bits(c),
        state.entropy_bits(a | b),
        state.entropy_bits(b | c),
        state.entropy_bits(a | c),
        state.entropy_bits(a | b | c),
    ];
    let t = s[0] as i64 + s[1] as i64 + s[2] as i64 - s[3] as i64 - s[4] as i64 - s[5] as i64
        + s[6] as i64;
    (s, t)
}

/// Independent Wilson-loop content readable inside a region: 0 means the four
/// global sectors have identical reduced states there.
#[must_use]
pub fn loop_content(lat: &Lattice, region: Mask) -> usize {
    let toric = Css::toric(lat);
    let plaqs_only: Vec<Mask> = lat.plaqs[..lat.plaqs.len() - 1].to_vec();
    let comp = toric.full ^ region;
    Css::inside(&toric.z_gens, comp) - Css::inside(&plaqs_only, comp)
}

/// Brute force: the deconfined vacuum as a uniform superposition over the
/// orbit of the all-zero pixel frame under reversible star flips. For a
/// region, G = M M^T over configurations; the check demands G^2 = c G
/// exactly (flat Schmidt spectrum), rank = tr G / c a power of two, and
/// log2(rank) equal to the GF(2) entropy. Returns (orbit size, regions checked).
#[must_use]
pub fn brute_force(l: usize, regions: &[Mask]) -> Option<(usize, usize)> {
    let lat = Lattice::new(l)?;
    let mut orbit: Vec<Mask> = vec![0];
    for &s in &lat.stars {
        let mut add: Vec<Mask> = orbit.iter().map(|&o| o ^ s).collect();
        orbit.append(&mut add);
        orbit.sort_unstable();
        orbit.dedup();
    }
    let toric = Css::toric(&lat);
    for &p in &lat.plaqs {
        // zero flux on every configuration of the orbit
        if orbit.iter().any(|&o| (o & p).count_ones() % 2 != 0) {
            return None;
        }
    }
    let mut checked = 0;
    for &region in regions {
        let mut rows: BTreeMap<Mask, Vec<Mask>> = BTreeMap::new();
        for &o in &orbit {
            rows.entry(o & region).or_default().push(o & !region);
        }
        let keys: Vec<&Vec<Mask>> = rows.values().collect();
        let k = keys.len();
        let mut g = vec![0u64; k * k];
        for i in 0..k {
            for j in 0..k {
                let mut count = 0u64;
                for b in keys[i] {
                    if keys[j].binary_search(b).is_ok() {
                        count += 1;
                    }
                }
                g[i * k + j] = count;
            }
        }
        let mut g2 = vec![0u64; k * k];
        for i in 0..k {
            for j in 0..k {
                g2[i * k + j] = (0..k).map(|t| g[i * k + t] * g[t * k + j]).sum();
            }
        }
        if g[0] == 0 || g2[0] % g[0] != 0 {
            return None;
        }
        let c = g2[0] / g[0];
        if (0..k * k).any(|t| g2[t] != c * g[t]) {
            return None;
        }
        let trace: u64 = (0..k).map(|i| g[i * k + i]).sum();
        if trace % c != 0 {
            return None;
        }
        let rank = trace / c;
        if !rank.is_power_of_two() || rank.trailing_zeros() as usize != toric.entropy_bits(region) {
            return None;
        }
        checked += 1;
    }
    Some((orbit.len(), checked))
}

fn join(v: &[usize]) -> String {
    v.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// Deterministic receipt (HBP rows, json=0).
#[must_use]
pub fn receipt() -> String {
    let mut rows: Vec<String> = Vec::new();
    let lat = Lattice::new(8).expect("L = 8 is in range");
    let toric = Css::toric(&lat);
    let electric = Css::electric(&lat);
    let pixels = Css::pixels(&lat);
    rows.push(format!(
        "LATTICE|L=8|links={}|star_generators={}|z_generators={}|pure={}|json=0",
        lat.n,
        gf2_rank(&toric.x_gens),
        gf2_rank(&toric.z_gens),
        u8::from(toric.is_pure())
    ));
    for (name, st) in [
        ("deconfined", &toric),
        ("confined", &electric),
        ("pixels", &pixels),
    ] {
        rows.push(format!(
            "STATE|name={name}|pure={}|gauss_law={}|zero_flux={}|json=0",
            u8::from(st.is_pure()),
            u8::from(st.gauss_law(&lat)),
            u8::from(st.zero_flux(&lat))
        ));
    }
    for r in [3i64, 2] {
        let reg = kp_regions(&lat, r);
        let sizes: Vec<usize> = reg.iter().map(|m| m.count_ones() as usize).collect();
        let (s, t) = topological_bits(&toric, &reg);
        let unions = [
            reg[0],
            reg[1],
            reg[2],
            reg[0] | reg[1],
            reg[1] | reg[2],
            reg[0] | reg[2],
            reg[0] | reg[1] | reg[2],
        ];
        let cuts: Vec<usize> = unions.iter().map(|&m| lat.cut_stars(m)).collect();
        let law = s.iter().zip(&cuts).all(|(&e, &c)| e + 1 == c);
        let (_, te) = topological_bits(&electric, &reg);
        let (_, tp) = topological_bits(&pixels, &reg);
        rows.push(format!(
            "KP_DISK|R={r}|sizes={}|S_deconfined={}|cut_stars={}|S=cut_stars-1={}|S_topo_bits={t}|json=0",
            join(&sizes),
            join(&s),
            join(&cuts),
            u8::from(law)
        ));
        rows.push(format!(
            "KP_CONTROLS|R={r}|S_topo_confined={te}|S_topo_pixels={tp}|S_confined_disk={}|json=0",
            electric.entropy_bits(unions[6])
        ));
    }
    let disk = kp_regions(&lat, 3);
    let row_strip = (0..8).fold(0u128, |m, x| m | (1u128 << (2 * x)));
    rows.push(format!(
        "LOCALITY|disk_loop_content={}|row_strip_loop_content={}|meaning=global_sector_readable_only_from_a_region_that_wraps_the_torus|json=0",
        loop_content(&lat, disk[0] | disk[1] | disk[2]),
        loop_content(&lat, row_strip)
    ));
    let all2: Vec<Mask> = (1u128..256).collect();
    let b2 = brute_force(2, &all2);
    let regions3: Vec<Mask> = (1..=9usize)
        .map(|k| (1u128 << k) - 1)
        .chain([
            0b1011_0110_0011u128,
            0b10_1010_1010_1010_1010u128 & ((1u128 << 18) - 1),
        ])
        .collect();
    let b3 = brute_force(3, &regions3);
    let fmt = |b: Option<(usize, usize)>| match b {
        Some((o, c)) => format!("orbit={o}|regions_agree={c}|verdict=MEASURED_PASS"),
        None => "verdict=MEASURED_FAIL".to_string(),
    };
    rows.push(format!("BRUTE_FORCE|L=2|{}|json=0", fmt(b2)));
    rows.push(format!("BRUTE_FORCE|L=3|{}|json=0", fmt(b3)));
    rows.push(
        "BOUNDARY|gauge_group=Z2_toy|limits=zero_and_infinite_electric_coupling|intermediate_coupling=NOT_TESTED|SU2_Yang_Mills=NOT_TESTED|continuum_mass_gap=OPEN|float_used=0|json=0"
            .to_string(),
    );
    rows.join("\n") + "\n"
}

#[must_use]
pub fn contract() -> String {
    "Z2-PIXEL-TAG-ENTANGLEMENT-V1|routes=/ent/z2,/ent/z2/contract|pixels=link_values|tags=B_p,A_v\n\
     |bonds=Gauss_law|states=deconfined,confined,pixels|method=GF2_rank_plus_brute_force_L2_L3\n\
     |claim=one_bit_of_entanglement_survives_the_Kitaev_Preskill_cancellation_in_the_deconfined_vacuum_and_none_in_the_confined_vacuum\n\
     |scope=Z2_toy_two_limits_only|SU2=NOT_TESTED|continuum_mass_gap=OPEN|json=0\n"
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lattice_and_purity() {
        let lat = Lattice::new(8).expect("range");
        let t = Css::toric(&lat);
        assert_eq!(
            (lat.n, gf2_rank(&t.x_gens), gf2_rank(&t.z_gens)),
            (128, 63, 65)
        );
        assert!(t.is_pure() && t.gauss_law(&lat) && t.zero_flux(&lat));
        assert!(Lattice::new(1).is_none() && Lattice::new(9).is_none());
    }

    #[test]
    fn topological_bit_and_controls() {
        let lat = Lattice::new(8).expect("range");
        let reg = kp_regions(&lat, 3);
        let (s, t) = topological_bits(&Css::toric(&lat), &reg);
        assert_eq!(s, [10, 9, 9, 15, 14, 15, 15]);
        assert_eq!(t, -1);
        assert_eq!(topological_bits(&Css::electric(&lat), &reg).1, 0);
        assert_eq!(topological_bits(&Css::pixels(&lat), &reg).1, 0);
        assert!(Css::electric(&lat).gauss_law(&lat));
        assert!(!Css::pixels(&lat).gauss_law(&lat));
    }

    #[test]
    fn locality_and_brute_force() {
        let lat = Lattice::new(8).expect("range");
        let d = kp_regions(&lat, 3);
        assert_eq!(loop_content(&lat, d[0] | d[1] | d[2]), 0);
        let row = (0..8).fold(0u128, |m, x| m | (1u128 << (2 * x)));
        assert_eq!(loop_content(&lat, row), 1);
        let all2: Vec<Mask> = (1u128..256).collect();
        assert_eq!(brute_force(2, &all2), Some((8, 255)));
    }

    #[test]
    fn tampered_generator_set_is_detected() {
        let lat = Lattice::new(4).expect("range");
        let mut t = Css::toric(&lat);
        t.z_gens.pop();
        assert!(!t.is_pure());
        let mut u = Css::toric(&lat);
        u.x_gens[0] = u.x_gens[1];
        assert!(!u.is_pure());
    }
}
