#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::{string::String, vec::Vec};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MetricSnapshot {
    pub exec_time_ns: u64,
    pub queue_time_ns: u64,
    pub fuel_used: u64,
    pub fuel_budget: u64,
    pub memory_bytes: u64,
    pub cpu_ns: u64,
    pub ingress_bytes: u64,
    pub egress_bytes: u64,
    pub success: bool,
    pub qca_score: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SignalVector {
    pub latency_score: f64,
    pub load_score: f64,
    pub energy_score: f64,
    pub memory_score: f64,
    pub network_score: f64,
    pub reliability_score: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PressureIndex {
    pub compute: f64,
    pub memory: f64,
    pub energy: f64,
    pub network: f64,
    pub global: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CapacityEnvelope {
    pub max_throughput: f64,
    pub optimal_latency: f64,
    pub saturation_point: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnomalyFlag {
    MemoryLeak,
    Instability,
    Saturated,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnomalyReport {
    pub flags: Vec<AnomalyFlag>,
    pub severity: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeInsight {
    pub signal: SignalVector,
    pub pressure: PressureIndex,
    pub anomalies: AnomalyReport,
    pub action_hint: Option<String>,
}
