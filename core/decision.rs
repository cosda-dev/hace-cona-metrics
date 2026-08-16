#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::string::String;

use super::model::PressureIndex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TopologyAction {
    Split { amo_id: String },
    Merge { a: String, b: String },
    None,
}

pub trait AlliagAdvisor {
    fn predict_pressure(&self, amo_id: &str) -> f64;
    fn suggest_action(&self, amo_id: &str) -> Option<TopologyAction>;
}

#[derive(Debug, Clone, Copy)]
pub struct TopologyDecisionEngine {
    pub split_threshold: f64,
    pub merge_threshold: f64,
}

impl Default for TopologyDecisionEngine {
    fn default() -> Self {
        Self {
            split_threshold: 0.75,
            merge_threshold: 0.30,
        }
    }
}

impl TopologyDecisionEngine {
    pub fn decide(&self, pressure: PressureIndex, overlap: f64, slope: f64) -> TopologyAction {
        if pressure.global > self.split_threshold && slope > 0.0 {
            return TopologyAction::Split {
                amo_id: "self".to_string(),
            };
        }

        if pressure.global < self.merge_threshold && overlap > 0.7 {
            return TopologyAction::Merge {
                a: "self".to_string(),
                b: "peer".to_string(),
            };
        }

        TopologyAction::None
    }

    pub fn decide_with_alliag<A: AlliagAdvisor>(
        &self,
        amo_id: &str,
        pressure: PressureIndex,
        overlap: f64,
        slope: f64,
        alliag: &A,
    ) -> TopologyAction {
        if let Some(action) = alliag.suggest_action(amo_id) {
            return action;
        }

        let predicted = alliag.predict_pressure(amo_id);
        let fused_global = 0.7 * pressure.global + 0.3 * predicted;
        self.decide(
            PressureIndex {
                global: fused_global,
                ..pressure
            },
            overlap,
            slope,
        )
    }
}
