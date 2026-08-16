#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::collections::VecDeque;

use super::{
    decision::TopologyAction,
    math::{ewma, normalize},
    model::{
        AnomalyFlag, AnomalyReport, CapacityEnvelope, MetricSnapshot, PressureIndex, RuntimeInsight,
        SignalVector,
    },
};

#[derive(Debug, Clone)]
pub struct MetricsAccumulator {
    history: VecDeque<MetricSnapshot>,
    signal: SignalVector,
    pressure: PressureIndex,
    alpha: f64,
    max_samples: usize,
}

impl Default for MetricsAccumulator {
    fn default() -> Self {
        Self {
            history: VecDeque::new(),
            signal: SignalVector {
                reliability_score: 1.0,
                ..SignalVector::default()
            },
            pressure: PressureIndex::default(),
            alpha: 0.2,
            max_samples: 1000,
        }
    }
}

impl MetricsAccumulator {
    pub fn ingest(&mut self, snap: MetricSnapshot) -> RuntimeInsight {
        self.push_history(snap);

        let next_signal = SignalVector {
            latency_score: normalize(snap.exec_time_ns as f64, 0.0, 20_000_000.0),
            load_score: normalize(snap.queue_time_ns as f64, 0.0, 10_000_000.0),
            energy_score: {
                if snap.fuel_budget == 0 {
                    1.0
                } else {
                    normalize(snap.fuel_used as f64 / snap.fuel_budget as f64, 0.0, 1.0)
                }
            },
            memory_score: normalize(snap.memory_bytes as f64, 0.0, 512.0 * 1024.0 * 1024.0),
            network_score: normalize(
                (snap.ingress_bytes + snap.egress_bytes) as f64,
                0.0,
                4.0 * 1024.0 * 1024.0,
            ),
            reliability_score: if snap.success { 1.0 } else { 0.0 },
        };

        self.signal = SignalVector {
            latency_score: ewma(self.signal.latency_score, next_signal.latency_score, self.alpha),
            load_score: ewma(self.signal.load_score, next_signal.load_score, self.alpha),
            energy_score: ewma(self.signal.energy_score, next_signal.energy_score, self.alpha),
            memory_score: ewma(self.signal.memory_score, next_signal.memory_score, self.alpha),
            network_score: ewma(self.signal.network_score, next_signal.network_score, self.alpha),
            reliability_score: ewma(
                self.signal.reliability_score,
                next_signal.reliability_score,
                self.alpha,
            ),
        };

        self.pressure = derive_pressure(self.signal);
        let anomalies = detect_anomaly(self.signal, self.pressure);
        let action_hint = match self.suggest_action() {
            TopologyAction::Split { amo_id } => Some(format!("split:{amo_id}")),
            TopologyAction::Merge { a, b } => Some(format!("merge:{a}:{b}")),
            TopologyAction::None => None,
        };

        RuntimeInsight {
            signal: self.signal,
            pressure: self.pressure,
            anomalies,
            action_hint,
        }
    }

    pub fn history(&self) -> &VecDeque<MetricSnapshot> {
        &self.history
    }

    pub fn signal(&self) -> SignalVector {
        self.signal
    }

    pub fn pressure(&self) -> PressureIndex {
        self.pressure
    }

    pub fn capacity_envelope(&self) -> CapacityEnvelope {
        let saturation = self.pressure.global;
        CapacityEnvelope {
            max_throughput: (1.0 - saturation).max(0.0) * 1000.0,
            optimal_latency: (1.0 - self.signal.latency_score).max(0.0) * 1_000_000.0,
            saturation_point: saturation,
        }
    }

    pub fn suggest_action(&self) -> TopologyAction {
        if self.pressure.global > 0.75 {
            return TopologyAction::Split {
                amo_id: "self".to_string(),
            };
        }

        if self.pressure.global < 0.3 {
            return TopologyAction::Merge {
                a: "self".to_string(),
                b: "peer".to_string(),
            };
        }

        TopologyAction::None
    }

    fn push_history(&mut self, snap: MetricSnapshot) {
        self.history.push_back(snap);
        while self.history.len() > self.max_samples {
            self.history.pop_front();
        }
    }
}

fn derive_pressure(s: SignalVector) -> PressureIndex {
    let compute = s.latency_score * s.load_score;
    let memory = s.memory_score;
    let energy = s.energy_score;
    let network = s.network_score;
    let global = (compute * 0.35)
        + (memory * 0.20)
        + (energy * 0.20)
        + (network * 0.15)
        + ((1.0 - s.reliability_score) * 0.10);

    PressureIndex {
        compute,
        memory,
        energy,
        network,
        global,
    }
}

fn detect_anomaly(signal: SignalVector, pressure: PressureIndex) -> AnomalyReport {
    let mut flags = Vec::new();

    if signal.memory_score > 0.9 {
        flags.push(AnomalyFlag::MemoryLeak);
    }
    if signal.reliability_score < 0.9 {
        flags.push(AnomalyFlag::Instability);
    }
    if pressure.global > 0.8 {
        flags.push(AnomalyFlag::Saturated);
    }

    AnomalyReport {
        severity: pressure.global,
        flags,
    }
}
