//! CONA Metrics - Analytics and Prediction Engine

pub mod core;

pub use core::collector::MetricsAccumulator;
pub use core::decision::{TopologyAction, TopologyDecisionEngine, AlliagAdvisor};
pub use core::market::{HpCandidate, HpMarket, HpScore};
pub use core::math::{ewma, linear_slope, normalize};
pub use core::model::{
    AnomalyFlag, AnomalyReport, CapacityEnvelope, MetricSnapshot, PressureIndex, RuntimeInsight,
    SignalVector,
};
pub use core::predictor::{CapacityPredictor, EwmaCapacityPredictor};