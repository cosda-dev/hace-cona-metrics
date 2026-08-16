#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::vec::Vec;
use core::time::Duration;

use super::{
    decision::{TopologyAction, TopologyDecisionEngine},
    math::linear_slope,
    model::SignalVector,
};

pub trait CapacityPredictor {
    fn forecast_pressure(&self, history: &[SignalVector], horizon: Duration) -> f64;
    fn overlap_score(&self, shared_neps: usize, shared_sio: usize, total_components: usize) -> f64;
    fn risk_score(&self, history: &[SignalVector]) -> f64;
    fn suggest_action(
        &self,
        pressure: f64,
        overlap: f64,
        slope: f64,
        engine: TopologyDecisionEngine,
    ) -> TopologyAction;
}

#[derive(Debug, Clone, Copy)]
pub struct EwmaCapacityPredictor {
    pub alpha: f64,
}

impl Default for EwmaCapacityPredictor {
    fn default() -> Self {
        Self { alpha: 0.3 }
    }
}

impl CapacityPredictor for EwmaCapacityPredictor {
    fn forecast_pressure(&self, history: &[SignalVector], horizon: Duration) -> f64 {
        if history.is_empty() {
            return 0.0;
        }
        let mut ew = history[0].latency_score * history[0].load_score;
        for v in history.iter().skip(1) {
            let x = v.latency_score * v.load_score;
            ew = self.alpha * x + (1.0 - self.alpha) * ew;
        }

        let slope = linear_slope(
            &history
                .iter()
                .map(|v| v.latency_score * v.load_score)
                .collect::<Vec<f64>>(),
        );
        let horizon_factor = (horizon.as_secs_f64() / 3600.0).clamp(0.0, 24.0);
        (ew + slope * horizon_factor).clamp(0.0, 1.0)
    }

    fn overlap_score(&self, shared_neps: usize, shared_sio: usize, total_components: usize) -> f64 {
        if total_components == 0 {
            return 0.0;
        }
        ((shared_neps + shared_sio) as f64 / total_components as f64).clamp(0.0, 1.0)
    }

    fn risk_score(&self, history: &[SignalVector]) -> f64 {
        if history.is_empty() {
            return 0.0;
        }
        let mut risk = 0.0;
        for v in history {
            let instability = 1.0 - v.reliability_score;
            risk += (v.memory_score * 0.5) + (instability * 0.5);
        }
        (risk / history.len() as f64).clamp(0.0, 1.0)
    }

    fn suggest_action(
        &self,
        pressure: f64,
        overlap: f64,
        slope: f64,
        engine: TopologyDecisionEngine,
    ) -> TopologyAction {
        engine.decide(
            super::model::PressureIndex {
                global: pressure,
                ..Default::default()
            },
            overlap,
            slope,
        )
    }
}
