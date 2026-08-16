#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HpScore {
    pub efficiency: f64,
    pub latency: f64,
    pub reliability: f64,
}

impl HpScore {
    pub fn rank(self) -> f64 {
        (self.efficiency * 0.5) + ((1.0 - self.latency) * 0.3) + (self.reliability * 0.2)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct HpCandidate {
    pub hp_id: String,
    pub nep_id: String,
    pub score: HpScore,
}

#[derive(Debug, Default)]
pub struct HpMarket;

impl HpMarket {
    pub fn should_replace(current: HpScore, candidate: HpScore) -> bool {
        candidate.rank() > current.rank() * 1.2
    }

    pub fn select_best(candidates: &[HpCandidate]) -> Option<HpCandidate> {
        candidates
            .iter()
            .max_by(|a, b| a.score.rank().total_cmp(&b.score.rank()))
            .cloned()
    }

    pub fn rank_all(candidates: &[HpCandidate]) -> Vec<HpCandidate> {
        let mut out = candidates.to_vec();
        out.sort_by(|a, b| b.score.rank().total_cmp(&a.score.rank()));
        out
    }
}
