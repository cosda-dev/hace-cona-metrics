#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod collector;
pub mod decision;
pub mod market;
pub mod math;
pub mod model;
pub mod predictor;

pub use collector::MetricsAccumulator;
pub use decision::{AlliagAdvisor, TopologyAction, TopologyDecisionEngine};
pub use market::{HpCandidate, HpMarket, HpScore};
pub use math::{ewma, linear_slope, normalize};
pub use model::{
    AnomalyFlag, AnomalyReport, CapacityEnvelope, MetricSnapshot, PressureIndex, RuntimeInsight,
    SignalVector,
};
pub use predictor::{CapacityPredictor, EwmaCapacityPredictor};
