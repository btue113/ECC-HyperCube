//! Part B: Equal-rate 5G NR Polar (`SCL8`, `ASCL128` + CRC-11) and Soft BCH (Chase-II, p = 0, 4, 6)
//! baselines at `(255, 175)` and `(1023, 781)` (`experiment/eg-soft`).

use std::time::Instant;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn gaussian(&mut self) -> f64 {
        let a = ((self.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        let b = ((self.next() >> 11) as f64 + 0.5) / ((1u64 << 53) as f64);
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

fn sigma_for_ebn0(db: f64, n: usize, k: usize) -> f64 {
    (1.0 / (2.0 * (k as f64 / n as f64) * 10f64.powf(db / 10.0))).sqrt()
}

fn seed_for(tag: u64, n: usize, db: f64) -> u64 {
    let mut z = tag ^ ((n as u64) << 32) ^ (((db * 1000.0).round() as i64 as u64) << 8);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (z ^ (z >> 31)) | 1
}

// ============================================================================
// Part B1: 5G NR Polar (ported verbatim from benches/polar_5g.rs)
// ============================================================================

const Q_NMAX: [usize; 1024] = [
    0, 1, 2, 4, 8, 16, 32, 3, 5, 64, 9, 6, 17, 10, 18, 128, 12, 33, 65, 20, 256, 34, 24, 36, 7,
    129, 66, 512, 11, 40, 68, 130, 19, 13, 48, 14, 72, 257, 21, 132, 35, 258, 26, 513, 80, 37, 25,
    22, 136, 260, 264, 38, 514, 96, 67, 41, 144, 28, 69, 42, 516, 49, 74, 272, 160, 520, 288, 528,
    192, 544, 70, 44, 131, 81, 50, 73, 15, 320, 133, 52, 23, 134, 384, 76, 137, 82, 56, 27, 97,
    39, 259, 84, 138, 145, 261, 29, 43, 98, 515, 88, 140, 30, 146, 71, 262, 265, 161, 576, 45,
    100, 640, 51, 148, 46, 75, 266, 273, 517, 104, 162, 53, 193, 152, 77, 164, 768, 268, 274, 518,
    54, 83, 57, 521, 112, 135, 78, 289, 194, 85, 276, 522, 58, 168, 139, 99, 86, 60, 280, 89, 290,
    529, 524, 196, 141, 101, 147, 176, 142, 530, 321, 31, 200, 90, 545, 292, 322, 532, 263, 149,
    102, 105, 304, 296, 163, 92, 47, 267, 385, 546, 324, 208, 386, 150, 153, 165, 106, 55, 328,
    536, 577, 548, 113, 154, 79, 269, 108, 578, 224, 166, 519, 552, 195, 270, 641, 523, 275, 580,
    291, 59, 169, 560, 114, 277, 156, 87, 197, 116, 170, 61, 531, 525, 642, 281, 278, 526, 177,
    293, 388, 91, 584, 769, 198, 172, 120, 201, 336, 62, 282, 143, 103, 178, 294, 93, 644, 202,
    592, 323, 392, 297, 770, 107, 180, 151, 209, 284, 648, 94, 204, 298, 400, 608, 352, 325, 533,
    155, 210, 305, 547, 300, 109, 184, 534, 537, 115, 167, 225, 326, 306, 772, 157, 656, 329, 110,
    117, 212, 171, 776, 330, 226, 549, 538, 387, 308, 216, 416, 271, 279, 158, 337, 550, 672, 118,
    332, 579, 540, 389, 173, 121, 553, 199, 784, 179, 228, 338, 312, 704, 390, 174, 554, 581, 393,
    283, 122, 448, 353, 561, 203, 63, 340, 394, 527, 582, 556, 181, 295, 285, 232, 124, 205, 182,
    643, 562, 286, 585, 299, 354, 211, 401, 185, 396, 344, 586, 645, 593, 535, 240, 206, 95, 327,
    564, 800, 402, 356, 307, 301, 417, 213, 568, 832, 588, 186, 646, 404, 227, 896, 594, 418, 302,
    649, 771, 360, 539, 111, 331, 214, 309, 188, 449, 217, 408, 609, 596, 551, 650, 229, 159, 420,
    310, 541, 773, 610, 657, 333, 119, 600, 339, 218, 368, 652, 230, 391, 313, 450, 542, 334, 233,
    555, 774, 175, 123, 658, 612, 341, 777, 220, 314, 424, 395, 673, 583, 355, 287, 183, 234, 125,
    557, 660, 616, 342, 316, 241, 778, 563, 345, 452, 397, 403, 207, 674, 558, 785, 432, 357, 187,
    236, 664, 624, 587, 780, 705, 126, 242, 565, 398, 346, 456, 358, 405, 303, 569, 244, 595, 189,
    566, 676, 361, 706, 589, 215, 786, 647, 348, 419, 406, 464, 680, 801, 362, 590, 409, 570, 788,
    597, 572, 219, 311, 708, 598, 601, 651, 421, 792, 802, 611, 602, 410, 231, 688, 653, 248, 369,
    190, 364, 654, 659, 335, 480, 315, 221, 370, 613, 422, 425, 451, 614, 543, 235, 412, 343, 372,
    775, 317, 222, 426, 453, 237, 559, 833, 804, 712, 834, 661, 808, 779, 617, 604, 433, 720, 816,
    836, 347, 897, 243, 662, 454, 318, 675, 618, 898, 781, 376, 428, 665, 736, 567, 840, 625, 238,
    359, 457, 399, 787, 591, 678, 434, 677, 349, 245, 458, 666, 620, 363, 127, 191, 782, 407, 436,
    626, 571, 465, 681, 246, 707, 350, 599, 668, 790, 460, 249, 682, 573, 411, 803, 789, 709, 365,
    440, 628, 689, 374, 423, 466, 793, 250, 371, 481, 574, 413, 603, 366, 468, 655, 900, 805, 615,
    684, 710, 429, 794, 252, 373, 605, 848, 690, 713, 632, 482, 806, 427, 904, 414, 223, 663, 692,
    835, 619, 472, 455, 796, 809, 714, 721, 837, 716, 864, 810, 606, 912, 722, 696, 377, 435, 817,
    319, 621, 812, 484, 430, 838, 667, 488, 239, 378, 459, 622, 627, 437, 380, 818, 461, 496, 669,
    679, 724, 841, 629, 351, 467, 438, 737, 251, 462, 442, 441, 469, 247, 683, 842, 738, 899, 670,
    783, 849, 820, 728, 928, 791, 367, 901, 630, 685, 844, 633, 711, 253, 691, 824, 902, 686, 740,
    850, 375, 444, 470, 483, 415, 485, 905, 795, 473, 634, 744, 852, 960, 865, 693, 797, 906, 715,
    807, 474, 636, 694, 254, 717, 575, 913, 798, 811, 379, 697, 431, 607, 489, 866, 723, 486, 908,
    718, 813, 476, 856, 839, 725, 698, 914, 752, 868, 819, 814, 439, 929, 490, 623, 671, 739, 916,
    463, 843, 381, 497, 930, 821, 726, 961, 872, 492, 631, 729, 700, 443, 741, 845, 920, 382, 822,
    851, 730, 498, 880, 742, 445, 471, 635, 932, 687, 903, 825, 500, 846, 745, 826, 732, 446, 962,
    936, 475, 853, 867, 637, 907, 487, 695, 746, 828, 753, 854, 857, 504, 799, 255, 964, 909, 719,
    477, 915, 638, 748, 944, 869, 491, 699, 754, 858, 478, 968, 383, 910, 815, 976, 870, 917, 727,
    493, 873, 701, 931, 756, 860, 499, 731, 823, 922, 874, 918, 502, 933, 743, 760, 881, 494, 702,
    921, 501, 876, 847, 992, 447, 733, 827, 934, 882, 937, 963, 747, 505, 855, 924, 734, 829, 965,
    938, 884, 506, 749, 945, 966, 755, 859, 940, 830, 911, 871, 639, 888, 479, 946, 750, 969, 508,
    861, 757, 970, 919, 875, 862, 758, 948, 977, 923, 972, 761, 877, 952, 495, 703, 935, 978, 883,
    762, 503, 925, 878, 735, 993, 885, 939, 994, 980, 926, 764, 941, 967, 886, 831, 947, 507, 889,
    984, 751, 942, 996, 971, 890, 509, 949, 973, 1000, 892, 950, 863, 759, 1008, 510, 979, 953,
    763, 974, 954, 879, 981, 982, 927, 995, 765, 956, 887, 985, 997, 986, 943, 891, 998, 766, 511,
    988, 1001, 951, 1002, 893, 975, 894, 1009, 955, 1004, 1010, 957, 983, 958, 987, 1012, 999,
    1016, 767, 989, 1003, 990, 1005, 959, 1011, 1013, 895, 1006, 1014, 1017, 1018, 991, 1020, 1007,
    1015, 1019, 1021, 1022, 1023,
];

fn butterfly(v: &mut [bool]) {
    let mut h = 1;
    while h < v.len() {
        for b in v.chunks_exact_mut(2 * h) {
            let (l, u) = b.split_at_mut(h);
            for (a, c) in l.iter_mut().zip(u) {
                *a ^= *c;
            }
        }
        h *= 2;
    }
}

fn crc(bits: &[bool], poly: u32, width: u32) -> Vec<bool> {
    let mut r = 0u32;
    let mask = (1u32 << width) - 1;
    for &b in bits {
        let top = ((r >> (width - 1)) & 1 == 1) ^ b;
        r = (r << 1) & mask;
        if top {
            r ^= poly;
        }
    }
    (0..width).rev().map(|i| (r >> i) & 1 == 1).collect()
}

#[derive(Clone)]
struct PolarCode5G {
    n: usize,
    payload_len: usize,
    kind: Vec<u8>,
    crc_width: u32,
    crc_poly: u32,
    info_positions: Vec<usize>,
}

impl PolarCode5G {
    fn new(n: usize, payload_len: usize) -> Self {
        let q: Vec<usize> = Q_NMAX.iter().copied().filter(|&x| x < n).collect();
        let (crc_width, crc_poly) = (11u32, 0b11000100001u32);
        let k = payload_len + crc_width as usize;
        let mut kind = vec![1u8; n];
        for &i in &q[n - k..] {
            kind[i] = 0;
        }
        let info_positions = (0..n).filter(|&i| kind[i] == 0).collect();
        Self {
            n,
            payload_len,
            kind,
            crc_width,
            crc_poly,
            info_positions,
        }
    }

    fn encode(&self, msg: &[bool]) -> Vec<bool> {
        let mut b = msg.to_vec();
        b.extend(crc(msg, self.crc_poly, self.crc_width));
        let mut u = vec![false; self.n];
        for (&pos, &bit) in self.info_positions.iter().zip(&b) {
            u[pos] = bit;
        }
        butterfly(&mut u);
        u
    }

    fn extract_checked(&self, u: &[bool]) -> Option<Vec<bool>> {
        let b: Vec<bool> = self.info_positions.iter().map(|&i| u[i]).collect();
        let msg = &b[..self.payload_len];
        if crc(msg, self.crc_poly, self.crc_width)[..] != b[self.payload_len..] {
            return None;
        }
        for i in 0..self.n {
            if self.kind[i] != 0 && u[i] {
                return None;
            }
        }
        Some(msg.to_vec())
    }
}

#[inline(always)]
fn min_sum(a: f64, b: f64) -> f64 {
    let m = a.abs().min(b.abs());
    if (a.to_bits() ^ b.to_bits()) >> 63 != 0 {
        -m
    } else {
        m
    }
}

struct PolarSclDecoder {
    dims: u32,
    code: PolarCode5G,
    list_size: usize,
    active: usize,
    metrics: Vec<f64>,
    llrs: Vec<f64>,
    sums: Vec<bool>,
    llr_stride: usize,
    sum_stride: usize,
    candidates: Vec<(f64, usize, bool)>,
    used: Vec<bool>,
    deferred: Vec<usize>,
    order: Vec<usize>,
    tmp: Vec<bool>,
}

impl PolarSclDecoder {
    fn new(code: PolarCode5G, list_size: usize) -> Self {
        let n = code.n;
        Self {
            dims: n.trailing_zeros(),
            code,
            list_size,
            active: 1,
            metrics: vec![0.0; list_size],
            llrs: vec![0.0; list_size * 2 * n],
            sums: vec![false; list_size * n],
            llr_stride: 2 * n,
            sum_stride: n,
            candidates: Vec::with_capacity(2 * list_size),
            used: vec![false; list_size],
            deferred: Vec::with_capacity(list_size),
            order: Vec::with_capacity(list_size),
            tmp: vec![false; n],
        }
    }

    fn step(&mut self, d: u32, off: usize) {
        if d == 0 {
            let v = off;
            if self.code.kind[v] != 0 {
                for p in 0..self.active {
                    let l = self.llrs[p * self.llr_stride];
                    if l < 0.0 {
                        self.metrics[p] += -l;
                    }
                    self.sums[p * self.sum_stride + v] = false;
                }
                return;
            }
            self.candidates.clear();
            for p in 0..self.active {
                let l = self.llrs[p * self.llr_stride];
                let m = self.metrics[p];
                let (m0, m1) = if l >= 0.0 { (m, m + l) } else { (m - l, m) };
                self.candidates.push((m0, p, false));
                self.candidates.push((m1, p, true));
            }
            if self.candidates.len() > self.list_size {
                self.candidates
                    .select_nth_unstable_by(self.list_size - 1, |a, b| a.0.total_cmp(&b.0));
                self.candidates.truncate(self.list_size);
            }
            let new_active = self.candidates.len();
            self.used.fill(false);
            self.deferred.clear();
            for i in 0..new_active {
                let (m, p, b) = self.candidates[i];
                if !self.used[p] {
                    self.used[p] = true;
                    self.metrics[p] = m;
                    self.sums[p * self.sum_stride + v] = b;
                } else {
                    self.deferred.push(i);
                }
            }
            let mut free_slot = 0;
            for di in 0..self.deferred.len() {
                let (m, p, b) = self.candidates[self.deferred[di]];
                while self.used[free_slot] {
                    free_slot += 1;
                }
                self.used[free_slot] = true;
                self.metrics[free_slot] = m;
                self.llrs.copy_within(
                    p * self.llr_stride..p * self.llr_stride + self.llr_stride,
                    free_slot * self.llr_stride,
                );
                if v > 0 {
                    self.sums.copy_within(
                        p * self.sum_stride..p * self.sum_stride + v,
                        free_slot * self.sum_stride,
                    );
                }
                self.sums[free_slot * self.sum_stride + v] = b;
            }
            self.active = new_active;
            return;
        }
        let h = 1usize << (d - 1);
        let po = (1usize << d) - 1;
        let co = (1usize << (d - 1)) - 1;
        for p in 0..self.active {
            let b = p * self.llr_stride;
            for i in 0..h {
                let a = self.llrs[b + po + i];
                let c = self.llrs[b + po + h + i];
                self.llrs[b + co + i] = min_sum(a, c);
            }
        }
        self.step(d - 1, off);
        for p in 0..self.active {
            let b = p * self.llr_stride;
            let s = p * self.sum_stride + off;
            for i in 0..h {
                let a = self.llrs[b + po + i];
                let c = self.llrs[b + po + h + i];
                self.llrs[b + co + i] = if self.sums[s + i] { c - a } else { c + a };
            }
        }
        self.step(d - 1, off | h);
        for p in 0..self.active {
            let s = p * self.sum_stride + off;
            let (l, u) = self.sums[s..s + 2 * h].split_at_mut(h);
            for (a, c) in l.iter_mut().zip(u) {
                *a ^= *c;
            }
        }
    }

    fn decode_without_hard_fast(&mut self, llr: &[f64]) -> (Vec<bool>, bool) {
        let n = self.code.n;
        self.active = 1;
        self.metrics[0] = 0.0;
        let ro = n - 1;
        self.llrs[ro..ro + n].copy_from_slice(llr);
        self.step(self.dims, 0);

        self.order.clear();
        self.order.extend(0..self.active);
        let met = &self.metrics;
        self.order.sort_by(|&a, &b| met[a].total_cmp(&met[b]));

        let mut first = None;
        for &p in &self.order {
            let mut u = self.sums[p * n..(p + 1) * n].to_vec();
            butterfly(&mut u);
            if first.is_none() {
                first = Some(u.clone());
            }
            if let Some(m) = self.code.extract_checked(&u) {
                return (m, true);
            }
        }
        let u = first.unwrap();
        let m: Vec<bool> = self
            .code
            .info_positions
            .iter()
            .take(self.code.payload_len)
            .map(|&i| u[i])
            .collect();
        (m, false)
    }

    fn decode(&mut self, llr: &[f64]) -> (Vec<bool>, bool) {
        let n = self.code.n;
        for i in 0..n {
            self.tmp[i] = llr[i] < 0.0;
        }
        let mut t = std::mem::take(&mut self.tmp);
        butterfly(&mut t);
        let fast = self.code.extract_checked(&t);
        self.tmp = t;
        if let Some(m) = fast {
            return (m, true);
        }
        self.decode_without_hard_fast(llr)
    }
}

struct PolarAscl128 {
    levels: Vec<PolarSclDecoder>,
    tmp: Vec<bool>,
}

impl PolarAscl128 {
    fn new(code: PolarCode5G) -> Self {
        let levels = [1usize, 2, 4, 8, 16, 32, 64, 128]
            .iter()
            .map(|&l| PolarSclDecoder::new(code.clone(), l))
            .collect();
        let n = code.n;
        Self {
            levels,
            tmp: vec![false; n],
        }
    }

    fn decode(&mut self, llr: &[f64]) -> (Vec<bool>, bool) {
        let n = self.levels[0].code.n;
        for i in 0..n {
            self.tmp[i] = llr[i] < 0.0;
        }
        let mut t = std::mem::take(&mut self.tmp);
        butterfly(&mut t);
        let fast = self.levels[0].code.extract_checked(&t);
        self.tmp = t;
        if let Some(m) = fast {
            return (m, true);
        }
        for i in 0..self.levels.len() - 1 {
            let (m, ok) = self.levels[i].decode_without_hard_fast(llr);
            if ok {
                return (m, true);
            }
        }
        self.levels.last_mut().unwrap().decode_without_hard_fast(llr)
    }
}

// ============================================================================
// Part B2: Narrow-Sense Primitive Binary BCH + Chase-II (Gray-code syndromes)
// ============================================================================

struct BchCode {
    n: usize,
    k: usize,
    t: usize,
    alpha_to: Vec<u16>,
    index_of: Vec<u16>, // index_of[0] = n as sentinel
    /// `odd_pow[r * n + j] = alpha^((j * (2r + 1)) % n)` for `r in 0..t, j in 0..n`.
    odd_pow: Vec<u16>,
    /// Generator polynomial coefficients (degree `n - k`), used in self-test encoding.
    gen_poly: Vec<u8>,
}

impl BchCode {
    fn new(m: u32, prim_poly: usize, t: usize) -> Self {
        let n = (1usize << m) - 1;
        let mut alpha_to = vec![0u16; n];
        let mut index_of = vec![n as u16; n + 1];
        let mut x = 1usize;
        for i in 0..n {
            alpha_to[i] = x as u16;
            index_of[x] = i as u16;
            x <<= 1;
            if (x >> m) != 0 {
                x ^= prim_poly;
            }
        }

        // Compute cyclotomic cosets up to 2t to verify k and build g(X) for self-tests.
        let mut seen = vec![false; n];
        let mut gen_poly = vec![1u8];
        for start in 1..=2 * t {
            if seen[start] {
                continue;
            }
            let mut coset = Vec::new();
            let mut cur = start % n;
            while !seen[cur] {
                seen[cur] = true;
                coset.push(cur);
                cur = (cur * 2) % n;
            }
            // Minimal polynomial over GF(2): prod_{e in coset} (X - alpha^e)
            let mut mpoly = vec![0u16; coset.len() + 1];
            mpoly[0] = 1;
            let mut deg = 0usize;
            for &e in &coset {
                // multiply by (X + alpha^e)
                let ae = alpha_to[e];
                for i in (0..=deg).rev() {
                    mpoly[i + 1] ^= mpoly[i];
                    let prod = if mpoly[i] == 0 {
                        0
                    } else {
                        alpha_to[(index_of[mpoly[i] as usize] as usize + index_of[ae as usize] as usize) % n]
                    };
                    mpoly[i] = prod;
                }
                deg += 1;
            }
            let min_gf2: Vec<u8> = mpoly
                .iter()
                .map(|&v| {
                    assert!(v <= 1, "minimal poly coef not in GF(2): {v}");
                    v as u8
                })
                .collect();
            let mut next_g = vec![0u8; gen_poly.len() + min_gf2.len() - 1];
            for (i, &a) in gen_poly.iter().enumerate() {
                if a == 0 {
                    continue;
                }
                for (j, &b) in min_gf2.iter().enumerate() {
                    next_g[i + j] ^= b;
                }
            }
            gen_poly = next_g;
        }
        let parity_len = gen_poly.len() - 1;
        let k = n - parity_len;

        let mut odd_pow = vec![0u16; t * n];
        for r in 0..t {
            let step = 2 * r + 1;
            let mut idx = 0usize;
            for j in 0..n {
                odd_pow[r * n + j] = alpha_to[idx];
                idx = (idx + step) % n;
            }
        }

        Self {
            n,
            k,
            t,
            alpha_to,
            index_of,
            odd_pow,
            gen_poly,
        }
    }

    #[inline(always)]
    fn gf_mul(&self, a: u16, b: u16) -> u16 {
        if a == 0 || b == 0 {
            0
        } else {
            let ia = self.index_of[a as usize] as usize;
            let ib = self.index_of[b as usize] as usize;
            let mut s = ia + ib;
            if s >= self.n {
                s -= self.n;
            }
            self.alpha_to[s]
        }
    }

    #[inline(always)]
    fn gf_sq(&self, a: u16) -> u16 {
        if a == 0 {
            0
        } else {
            let ia = self.index_of[a as usize] as usize;
            let mut s = ia + ia;
            if s >= self.n {
                s -= self.n;
            }
            self.alpha_to[s]
        }
    }

    #[inline(always)]
    fn gf_div(&self, a: u16, b: u16) -> u16 {
        if a == 0 {
            0
        } else {
            let ia = self.index_of[a as usize] as usize;
            let ib = self.index_of[b as usize] as usize;
            let s = if ia >= ib { ia - ib } else { ia + self.n - ib };
            self.alpha_to[s]
        }
    }

    fn encode(&self, msg: &[bool]) -> Vec<bool> {
        assert_eq!(msg.len(), self.k);
        let p = self.n - self.k;
        let mut cw = vec![false; self.n];
        for i in 0..self.k {
            cw[p + i] = msg[i];
        }
        let mut rem: Vec<u8> = cw.iter().map(|&b| b as u8).collect();
        for deg in (p..self.n).rev() {
            if rem[deg] != 0 {
                let sh = deg - p;
                for (i, &g) in self.gen_poly.iter().enumerate() {
                    rem[sh + i] ^= g;
                }
            }
        }
        for i in 0..p {
            cw[i] = rem[i] != 0;
        }
        cw
    }

    fn odd_syndromes(&self, word: &[bool]) -> Vec<u16> {
        let mut syn = vec![0u16; self.t];
        for (j, &b) in word.iter().enumerate() {
            if b {
                for r in 0..self.t {
                    syn[r] ^= self.odd_pow[r * self.n + j];
                }
            }
        }
        syn
    }

    /// Berlekamp-Massey + Chien search + exact syndrome verification on `odd_syn[0..t]`.
    fn decode_from_odd_syndromes(&self, odd_syn: &[u16], out_locs: &mut Vec<usize>) -> bool {
        out_locs.clear();
        if odd_syn.iter().all(|&x| x == 0) {
            return true;
        }
        let t2 = 2 * self.t;
        let mut s = [0u16; 64]; // s[1..=t2]
        for r in 0..self.t {
            s[2 * r + 1] = odd_syn[r];
        }
        for k in 1..=self.t {
            s[2 * k] = self.gf_sq(s[k]);
        }

        let mut c = [0u16; 32];
        let mut b = [0u16; 32];
        c[0] = 1;
        b[0] = 1;
        let mut l = 0usize;
        let mut m_step = 1usize;
        let mut b_prev = 1u16;

        for n_step in 0..t2 {
            let mut d = s[n_step + 1];
            for i in 1..=l {
                d ^= self.gf_mul(c[i], s[n_step + 1 - i]);
            }
            if d == 0 {
                m_step += 1;
            } else if 2 * l <= n_step {
                let t_poly = c;
                let coef = self.gf_div(d, b_prev);
                let lim = (n_step + 1 - l).min(self.t + 1);
                for i in m_step..=lim.max(m_step) {
                    if i <= self.t + 1 && i - m_step <= self.t + 1 {
                        c[i] ^= self.gf_mul(coef, b[i - m_step]);
                    }
                }
                l = n_step + 1 - l;
                if l > self.t {
                    return false;
                }
                b = t_poly;
                b_prev = d;
                m_step = 1;
            } else {
                let coef = self.gf_div(d, b_prev);
                for i in m_step..=l {
                    c[i] ^= self.gf_mul(coef, b[i - m_step]);
                }
                m_step += 1;
            }
        }

        if l == 0 || l > self.t || c[l] == 0 {
            return false;
        }

        // Chien search over u = 0..n evaluating Lambda(alpha^u); root alpha^u corresponds to loc (n - u) % n.
        let mut terms = [0u16; 32];
        terms[1..=l].copy_from_slice(&c[1..=l]);
        for u in 0..self.n {
            let mut sum = c[0];
            for i in 1..=l {
                sum ^= terms[i];
            }
            if sum == 0 {
                let pos = if u == 0 { 0 } else { self.n - u };
                out_locs.push(pos);
            }
            for i in 1..=l {
                let ti = terms[i];
                if ti != 0 {
                    let mut idx = self.index_of[ti as usize] as usize + i;
                    if idx >= self.n {
                        idx -= self.n;
                    }
                    terms[i] = self.alpha_to[idx];
                }
            }
        }

        if out_locs.len() != l {
            return false;
        }

        // Critical validity check: all 2t syndromes vanish (equivalently all t odd syndromes match).
        for r in 0..self.t {
            let mut acc = odd_syn[r];
            for &pos in out_locs.iter() {
                acc ^= self.odd_pow[r * self.n + pos];
            }
            if acc != 0 {
                return false;
            }
        }
        true
    }

    /// Chase-II (`p = 0, 4, 6`) assuming all-zero tx word check optimization OR general output word.
    fn decode_chase_to_word(
        &self,
        ch_llr: &[f32],
        p: usize,
        out_word: &mut Vec<bool>,
    ) -> bool {
        let n = self.n;
        let t = self.t;
        out_word.resize(n, false);
        let mut h = vec![false; n];
        let mut abs_llr = vec![0.0f32; n];
        for i in 0..n {
            h[i] = ch_llr[i] > 0.0;
            abs_llr[i] = ch_llr[i].abs();
        }
        let base_syn = self.odd_syndromes(&h);
        if base_syn.iter().all(|&x| x == 0) {
            out_word.copy_from_slice(&h);
            return true;
        }

        let mut locs = Vec::with_capacity(t);
        if p == 0 {
            if self.decode_from_odd_syndromes(&base_syn, &mut locs) {
                out_word.copy_from_slice(&h);
                for &pos in &locs {
                    out_word[pos] ^= true;
                }
                return true;
            }
            out_word.copy_from_slice(&h);
            return false;
        }

        // Find p least reliable positions.
        let mut lrp = [0usize; 8];
        let mut lrp_val = [f32::INFINITY; 8];
        for (i, &a) in abs_llr.iter().enumerate() {
            if a < lrp_val[p - 1] {
                let mut pos = p - 1;
                while pos > 0 && a < lrp_val[pos - 1] {
                    lrp_val[pos] = lrp_val[pos - 1];
                    lrp[pos] = lrp[pos - 1];
                    pos -= 1;
                }
                lrp_val[pos] = a;
                lrp[pos] = i;
            }
        }

        let mut cur_syn = base_syn;
        let mut prev_g = 0usize;
        let mut best_cost = f64::INFINITY;
        let mut best_flips: Vec<usize> = Vec::new();
        let mut cand_flips: Vec<usize> = Vec::with_capacity(t + p);
        let total_pat = 1usize << p;

        for idx in 0..total_pat {
            let g = idx ^ (idx >> 1);
            if idx > 0 {
                let diff = g ^ prev_g;
                let bit = diff.trailing_zeros() as usize;
                let pos = lrp[bit];
                for r in 0..t {
                    cur_syn[r] ^= self.odd_pow[r * n + pos];
                }
                prev_g = g;
            }
            if self.decode_from_odd_syndromes(&cur_syn, &mut locs) {
                cand_flips.clear();
                let mut err_mask_bits = 0usize;
                for &pos in &locs {
                    let mut in_lrp = false;
                    for b in 0..p {
                        if lrp[b] == pos {
                            err_mask_bits ^= 1usize << b;
                            in_lrp = true;
                            break;
                        }
                    }
                    if !in_lrp {
                        cand_flips.push(pos);
                    }
                }
                let net_lrp_mask = g ^ err_mask_bits;
                for b in 0..p {
                    if (net_lrp_mask >> b) & 1 != 0 {
                        cand_flips.push(lrp[b]);
                    }
                }
                let cost: f64 = cand_flips.iter().map(|&pos| abs_llr[pos] as f64).sum();
                if cost < best_cost {
                    best_cost = cost;
                    best_flips.clear();
                    best_flips.extend_from_slice(&cand_flips);
                }
            }
        }

        out_word.copy_from_slice(&h);
        if best_cost.is_finite() {
            for &pos in &best_flips {
                out_word[pos] ^= true;
            }
            true
        } else {
            false
        }
    }
}

fn self_test() {
    let mut rng = Rng(0xBADC_0FFE_E0DD_F00D);

    // 1. Polar self-test: noiseless + mild noise for (256, 175) and (1024, 781).
    for &(n, a) in &[(256usize, 175usize), (1024, 781)] {
        let code = PolarCode5G::new(n, a);
        let mut scl8 = PolarSclDecoder::new(code.clone(), 8);
        let mut ascl = PolarAscl128::new(code.clone());
        let msg: Vec<bool> = (0..a).map(|_| (rng.next() & 1) != 0).collect();
        let cw = code.encode(&msg);
        let mut llr = vec![0.0f64; n];
        for (i, &b) in cw.iter().enumerate() {
            // Note Polar convention: < 0 favors bit 1.
            llr[i] = if b { -4.0 } else { 4.0 };
        }
        let (d1, ok1) = scl8.decode(&llr);
        assert!(ok1 && d1 == msg, "SCL8 clean fail ({n}, {a})");
        let (d2, ok2) = ascl.decode(&llr);
        assert!(ok2 && d2 == msg, "ASCL128 clean fail ({n}, {a})");

        // Flip 3 positions softly
        for idx in [5usize, 41, 133] {
            llr[idx] = -0.35 * llr[idx].signum();
        }
        let (d3, ok3) = scl8.decode(&llr);
        assert!(ok3 && d3 == msg, "SCL8 noisy fail ({n}, {a})");
        let (d4, ok4) = ascl.decode(&llr);
        assert!(ok4 && d4 == msg, "ASCL128 noisy fail ({n}, {a})");
    }

    // 2. BCH self-test: exact dimensions, 100 random t-error recoveries on non-zero codewords, Chase-II (t+3).
    let bch_specs = [
        (8u32, 0x11dusize, 10usize, 255usize, 179usize),
        (8, 0x11d, 11, 255, 171),
        (10, 0x409, 24, 1023, 788),
        (10, 0x409, 25, 1023, 778),
    ];
    for &(m, poly, t, exp_n, exp_k) in &bch_specs {
        let bch = BchCode::new(m, poly, t);
        assert_eq!(bch.n, exp_n);
        assert_eq!(bch.k, exp_k);

        let mut out_w = Vec::new();
        for _ in 0..100 {
            let msg: Vec<bool> = (0..bch.k).map(|_| (rng.next() & 1) != 0).collect();
            let cw = bch.encode(&msg);
            assert!(bch.odd_syndromes(&cw).iter().all(|&x| x == 0));

            let mut rx = cw.clone();
            let mut chosen = Vec::new();
            while chosen.len() < t {
                let pos = (rng.next() as usize) % bch.n;
                if !chosen.contains(&pos) {
                    chosen.push(pos);
                    rx[pos] ^= true;
                }
            }
            let llrs: Vec<f32> = rx.iter().map(|&b| if b { 4.0 } else { -4.0 }).collect();
            let ok = bch.decode_chase_to_word(&llrs, 0, &mut out_w);
            assert!(ok && out_w == cw, "BCH({exp_n},{exp_k}) t-error decode failed");
        }

        // Verify Chase-II p=4 fixes t+3 errors when the 3 extra errors are the weakest magnitudes.
        let msg: Vec<bool> = (0..bch.k).map(|_| (rng.next() & 1) != 0).collect();
        let cw = bch.encode(&msg);
        let mut rx = cw.clone();
        let mut err_pos = Vec::new();
        while err_pos.len() < t + 3 {
            let pos = (rng.next() as usize) % bch.n;
            if !err_pos.contains(&pos) {
                err_pos.push(pos);
                rx[pos] ^= true;
            }
        }
        let mut llrs: Vec<f32> = rx.iter().map(|&b| if b { 5.0 } else { -5.0 }).collect();
        for &pos in &err_pos[..3] {
            llrs[pos] = if rx[pos] { 0.2 } else { -0.2 };
        }
        let ok = bch.decode_chase_to_word(&llrs, 4, &mut out_w);
        assert!(ok && out_w == cw, "BCH({exp_n},{exp_k}) Chase-II (t+3) failed");
    }

    eprintln!("SELF-TEST PASS: Polar (256,175)/(1024,781) + all 4 BCH codes & Chase-II verified");
}

fn gen_llr_cw(cw: &[bool], sigma: f64, noise_only: bool, rng: &mut Rng, out: &mut [f32]) {
    let scale = 2.0 / (sigma * sigma);
    for (c, &b) in cw.iter().enumerate() {
        let sig = if noise_only {
            0.0
        } else if b {
            1.0
        } else {
            -1.0
        };
        out[c] = (scale * (sig + sigma * rng.gaussian())) as f32;
    }
}

fn eval_polar(n: usize, payload_len: usize, dbs: &[f64], max_blocks: usize, stop_errs: usize, noise_blocks: usize) {
    let code = PolarCode5G::new(n, payload_len);
    let mut scl8 = PolarSclDecoder::new(code.clone(), 8);
    let mut ascl = PolarAscl128::new(code.clone());
    let mut ch_llr = vec![0.0f32; n];
    let mut polar_llr = vec![0.0f64; n];

    for &db in dbs {
        let sigma = sigma_for_ebn0(db, n, payload_len);
        let mut rng = Rng(seed_for(0x501A_4000, n, db));

        let (mut b8, mut e8, mut u8_, mut us8) = (0usize, 0usize, 0usize, 0.0f64);
        let (mut b128, mut e128, mut u128, mut us128) = (0usize, 0usize, 0usize, 0.0f64);
        let (mut done8, mut done128) = (false, false);

        for _ in 0..max_blocks {
            if done8 && done128 {
                break;
            }
            let msg: Vec<bool> = (0..payload_len).map(|_| (rng.next() & 1) != 0).collect();
            let cw = code.encode(&msg);
            gen_llr_cw(&cw, sigma, false, &mut rng, &mut ch_llr);
            for i in 0..n {
                polar_llr[i] = -(ch_llr[i] as f64);
            }

            if !done8 {
                let t0 = Instant::now();
                let (dec, crc_ok) = scl8.decode(&polar_llr);
                us8 += t0.elapsed().as_secs_f64() * 1e6;
                b8 += 1;
                if !crc_ok || dec != msg {
                    e8 += 1;
                    if crc_ok {
                        u8_ += 1;
                    }
                    if e8 >= stop_errs && b8 >= 200 {
                        done8 = true;
                    }
                }
            }
            if !done128 {
                let t0 = Instant::now();
                let (dec, crc_ok) = ascl.decode(&polar_llr);
                us128 += t0.elapsed().as_secs_f64() * 1e6;
                b128 += 1;
                if !crc_ok || dec != msg {
                    e128 += 1;
                    if crc_ok {
                        u128 += 1;
                    }
                    if e128 >= stop_errs && b128 >= 200 {
                        done128 = true;
                    }
                }
            }
        }
        println!(
            "({n},{payload_len}),{db:.2},Polar-SCL8+CRC11,{b8},{e8},{u8_},{:.4e},{:.2}",
            e8 as f64 / b8 as f64,
            us8 / b8 as f64
        );
        println!(
            "({n},{payload_len}),{db:.2},Polar-ASCL128+CRC11,{b128},{e128},{u128},{:.4e},{:.2}",
            e128 as f64 / b128 as f64,
            us128 / b128 as f64
        );
    }

    // Pure-noise acceptance at last db
    let db_n = *dbs.last().unwrap();
    let sigma = sigma_for_ebn0(db_n, n, payload_len);
    let mut rng = Rng(seed_for(0x501A_9999, n, db_n));
    let dummy_cw = vec![false; n];
    let (mut acc8, mut acc128) = (0usize, 0usize);
    let (mut nus8, mut nus128) = (0.0f64, 0.0f64);
    for _ in 0..noise_blocks {
        gen_llr_cw(&dummy_cw, sigma, true, &mut rng, &mut ch_llr);
        for i in 0..n {
            polar_llr[i] = -(ch_llr[i] as f64);
        }
        let t0 = Instant::now();
        if scl8.decode(&polar_llr).1 {
            acc8 += 1;
        }
        nus8 += t0.elapsed().as_secs_f64() * 1e6;
        let t1 = Instant::now();
        if ascl.decode(&polar_llr).1 {
            acc128 += 1;
        }
        nus128 += t1.elapsed().as_secs_f64() * 1e6;
    }
    println!(
        "# NOISE ({n},{payload_len}) @ {db_n:.2} dB: SCL8 accepted={acc8}/{noise_blocks} ({:.2} us), ASCL128 accepted={acc128}/{noise_blocks} ({:.2} us)",
        nus8 / noise_blocks as f64,
        nus128 / noise_blocks as f64
    );
}

fn eval_bch(
    bch: &BchCode,
    dbs: &[f64],
    p_caps: &[(usize, usize)],
    stop_errs: usize,
    noise_blocks: usize,
) {
    let n = bch.n;
    let k = bch.k;
    let t = bch.t;
    let zero_cw = vec![false; n];
    let mut ch_llr = vec![0.0f32; n];
    let mut out_w = Vec::new();

    for &db in dbs {
        let sigma = sigma_for_ebn0(db, n, k);
        let mut rng = Rng(seed_for(0xBCE0_0000 + t as u64, n, db));
        let max_b = p_caps.iter().map(|x| x.1).max().unwrap();

        struct T {
            p: usize,
            cap: usize,
            blocks: usize,
            errs: usize,
            und: usize,
            us: f64,
            done: bool,
        }
        let mut ts: Vec<T> = p_caps
            .iter()
            .map(|&(p, cap)| T {
                p,
                cap,
                blocks: 0,
                errs: 0,
                und: 0,
                us: 0.0,
                done: false,
            })
            .collect();

        for blk in 0..max_b {
            if ts.iter().all(|x| x.done || blk >= x.cap) {
                break;
            }
            gen_llr_cw(&zero_cw, sigma, false, &mut rng, &mut ch_llr);
            for st in &mut ts {
                if st.done || st.blocks >= st.cap {
                    continue;
                }
                let t0 = Instant::now();
                let conv = bch.decode_chase_to_word(&ch_llr, st.p, &mut out_w);
                st.us += t0.elapsed().as_secs_f64() * 1e6;
                st.blocks += 1;
                let non_zero = out_w.iter().any(|&b| b);
                if !conv || non_zero {
                    st.errs += 1;
                    if conv && non_zero {
                        st.und += 1;
                    }
                    if st.errs >= stop_errs && st.blocks >= 200 {
                        st.done = true;
                    }
                }
            }
        }
        for st in &ts {
            println!(
                "({n},{k},t={t}),{db:.2},BCH-Chase(p={}),{},{},{},{:.4e},{:.2}",
                st.p,
                st.blocks,
                st.errs,
                st.und,
                st.errs as f64 / st.blocks as f64,
                st.us / st.blocks as f64
            );
        }
    }

    // Pure noise check for p=0 and p=4
    let db_n = *dbs.last().unwrap();
    let sigma = sigma_for_ebn0(db_n, n, k);
    let mut rng = Rng(seed_for(0xBCE9_9999 + t as u64, n, db_n));
    let (mut acc0, mut acc4, mut us0, mut us4) = (0usize, 0usize, 0.0f64, 0.0f64);
    for _ in 0..noise_blocks {
        gen_llr_cw(&zero_cw, sigma, true, &mut rng, &mut ch_llr);
        let t0 = Instant::now();
        if bch.decode_chase_to_word(&ch_llr, 0, &mut out_w) {
            acc0 += 1;
        }
        us0 += t0.elapsed().as_secs_f64() * 1e6;
        let t1 = Instant::now();
        if bch.decode_chase_to_word(&ch_llr, 4, &mut out_w) {
            acc4 += 1;
        }
        us4 += t1.elapsed().as_secs_f64() * 1e6;
    }
    println!(
        "# NOISE BCH({n},{k},t={t}) @ {db_n:.2} dB: Chase(p=0) acc={acc0}/{noise_blocks} ({:.2} us), Chase(p=4) acc={acc4}/{noise_blocks} ({:.2} us)",
        us0 / noise_blocks as f64,
        us4 / noise_blocks as f64
    );
}

fn main() {
    self_test();
    println!("code,ebn0,decoder,blocks,errors,undetected,wer,mean_us");

    eval_polar(256, 175, &[2.5, 3.0, 3.25, 3.5, 4.0], 50_000, 100, 1_000);
    eval_polar(1024, 781, &[2.5, 3.0, 3.25, 3.5], 20_000, 100, 500);

    let dbs = [2.5, 3.0, 3.25, 3.5, 4.0];
    let bch4_lo = BchCode::new(8, 0x11d, 10);
    let bch4_hi = BchCode::new(8, 0x11d, 11);
    eval_bch(&bch4_lo, &dbs, &[(0, 50_000), (4, 50_000), (6, 20_000)], 100, 1_000);
    eval_bch(&bch4_hi, &dbs, &[(0, 50_000), (4, 50_000), (6, 20_000)], 100, 1_000);

    let bch5_lo = BchCode::new(10, 0x409, 24);
    let bch5_hi = BchCode::new(10, 0x409, 25);
    eval_bch(&bch5_lo, &dbs, &[(0, 15_000), (4, 15_000), (6, 5_000)], 100, 500);
    eval_bch(&bch5_hi, &dbs, &[(0, 15_000), (4, 15_000), (6, 5_000)], 100, 500);
}
