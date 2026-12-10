//! Connectivity generation (BNSS-1 section 3.6), CSR and CSC.
use crate::error::BuildError;
use crate::math::u53;
use crate::rng::{sm64_at, uniform_index};
use bionet_proto::Connectivity;

/// Read-only CSR view of a projection: synapse ids are positions in `targets`.
#[derive(Clone, Copy, Debug)]
pub struct Csr<'a> {
    pub row_ptr: &'a [u32],
    pub targets: &'a [u32],
}

/// Sorted `(pre, post)` pairs of a projection.
pub(crate) fn generate(
    proj: &str,
    conn: &Connectivity,
    n_pre: u32,
    n_post: u32,
    same: bool,
    key: u64,
) -> Result<Vec<(u32, u32)>, BuildError> {
    let too_many = || BuildError::TooManySynapses { proj: proj.to_string() };
    let limit = (u32::MAX - 1) as u64;
    let mut pairs: Vec<(u32, u32)> = Vec::new();
    match conn {
        Connectivity::AllToAll => {
            if (n_pre as u64) * (n_post as u64) > limit {
                return Err(too_many());
            }
            for i in 0..n_pre {
                for j in 0..n_post {
                    if !(same && i == j) {
                        pairs.push((i, j));
                    }
                }
            }
        }
        Connectivity::OneToOne => {
            if n_pre != n_post {
                return Err(BuildError::SizeMismatch { proj: proj.to_string(), pre: n_pre, post: n_post });
            }
            for i in 0..n_pre {
                pairs.push((i, i));
            }
        }
        Connectivity::FixedProb(p) => {
            let p = *p;
            if !(0.0..=1.0).contains(&p) {
                return Err(BuildError::InvalidProbability { proj: proj.to_string(), p });
            }
            for i in 0..n_pre {
                for j in 0..n_post {
                    let idx = (i as u64).wrapping_mul(n_post as u64).wrapping_add(j as u64);
                    let x = sm64_at(key, idx);
                    if u53(x) < p && !(same && i == j) {
                        pairs.push((i, j));
                    }
                    if pairs.len() as u64 > limit {
                        return Err(too_many());
                    }
                }
            }
        }
        Connectivity::FixedInDegree(k) => {
            let available = n_pre - if same { 1 } else { 0 };
            if *k > available {
                return Err(BuildError::InDegreeTooLarge { proj: proj.to_string(), k: *k, available });
            }
            if (*k as u64) * (n_post as u64) > limit {
                return Err(too_many());
            }
            let mut chosen: Vec<u32> = Vec::with_capacity(*k as usize);
            for j in 0..n_post {
                chosen.clear();
                let mut a: u64 = 0;
                while (chosen.len() as u32) < *k {
                    let x = sm64_at(key, ((j as u64) << 32) | a);
                    a += 1;
                    let c = uniform_index(x, n_pre);
                    if (same && c == j) || chosen.contains(&c) {
                        continue;
                    }
                    chosen.push(c);
                }
                for &c in &chosen {
                    pairs.push((c, j));
                }
            }
        }
    }
    pairs.sort_unstable();
    Ok(pairs)
}

/// CSR arrays plus the per-synapse source index.
pub(crate) fn to_csr(pairs: &[(u32, u32)], n_pre: u32) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut row_ptr = vec![0u32; n_pre as usize + 1];
    for &(i, _) in pairs {
        row_ptr[i as usize + 1] += 1;
    }
    for i in 0..n_pre as usize {
        row_ptr[i + 1] += row_ptr[i];
    }
    let targets = pairs.iter().map(|&(_, j)| j).collect();
    let sources = pairs.iter().map(|&(i, _)| i).collect();
    (row_ptr, targets, sources)
}

/// CSC by counting sort over synapse ids in id order: `(col_ptr, col_syn)`.
pub(crate) fn build_csc(targets: &[u32], n_post: u32) -> (Vec<u32>, Vec<u32>) {
    let mut col_ptr = vec![0u32; n_post as usize + 1];
    for &j in targets {
        col_ptr[j as usize + 1] += 1;
    }
    for j in 0..n_post as usize {
        col_ptr[j + 1] += col_ptr[j];
    }
    let mut fill: Vec<u32> = col_ptr[..n_post as usize].to_vec();
    let mut col_syn = vec![0u32; targets.len()];
    for (s, &j) in targets.iter().enumerate() {
        col_syn[fill[j as usize] as usize] = s as u32;
        fill[j as usize] += 1;
    }
    (col_ptr, col_syn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csc_matches_csr() {
        let pairs = generate("p", &Connectivity::FixedProb(0.4), 12, 9, false, 77).unwrap();
        let (row_ptr, targets, sources) = to_csr(&pairs, 12);
        let (col_ptr, col_syn) = build_csc(&targets, 9);
        assert_eq!(col_syn.len(), targets.len());
        for s in 0..targets.len() {
            let j = targets[s] as usize;
            let col = &col_syn[col_ptr[j] as usize..col_ptr[j + 1] as usize];
            assert!(col.contains(&(s as u32)));
            let i = sources[s] as usize;
            assert!(row_ptr[i] as usize <= s && s < row_ptr[i + 1] as usize);
        }
        for j in 0..9usize {
            let col = &col_syn[col_ptr[j] as usize..col_ptr[j + 1] as usize];
            assert!(col.windows(2).all(|w| w[0] < w[1]));
        }
    }
}
