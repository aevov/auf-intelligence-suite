/*
 * Afolabi Unified Framework (AUF) - NRT Middleman
 * Developed by Aevov AI Technologies (aevov.ai)
 * 
 * Layer 2: Neuroresonance Theory (NRT)
 * The Biological Filter. Defines how biological systems synchronize with the AFT field.
 * 
 * This module implements the "NRT Middleman" project, acting as the bridge between 
 * the mathematical AFT origin and the experiential QMT interface.
 */

// use anyhow::Result;
use ndarray::Array1;
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;
use uuid::Uuid;

const TAU: f32 = 2.0 * PI;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OscillatorState {
    pub phase: f32,
    pub natural_freq: f32,
    pub amplitude: f32,
    pub last_update: chrono::DateTime<chrono::Utc>,
}

impl OscillatorState {
    pub fn new(natural_freq: f32) -> Self {
        Self {
            phase: rand::random::<f32>() * TAU,
            natural_freq,
            amplitude: 1.0,
            last_update: chrono::Utc::now(),
        }
    }

    pub fn update(&mut self, dt: f32, coupling_force: f32) {
        // Kuramoto model for phase synchronization
        let phase_velocity = self.natural_freq + coupling_force;
        self.phase = (self.phase + phase_velocity * dt).rem_euclid(TAU);
        self.last_update = chrono::Utc::now();
    }
}

pub struct NrtMiddleman {
    pub user_id: Uuid,
    pub state: OscillatorState,
    pub interest_vector: Array1<f32>,
    pub field_resonance: f32,      // Current resonance with AFT field
    pub resonance_history: Vec<f32>,
}

impl NrtMiddleman {
    pub fn new(user_id: Uuid, interests: Vec<f32>) -> Self {
        let interest_vector = Array1::from(interests);
        // Map cognitive interests to natural frequency [0.1Hz - 10Hz]
        let natural_freq = 0.1 + (interest_vector.mean().unwrap_or(0.5) * 9.9);
        
        Self {
            user_id,
            state: OscillatorState::new(natural_freq),
            interest_vector,
            field_resonance: 0.0,
            resonance_history: Vec::with_capacity(100),
        }
    }

    /// Process synchronization with the Afolabi Field (AFT)
    pub fn process_aft_sync(&mut self, aft_phase: f32, coupling_k: f32, dt: f32) {
        // coupling_k represents the "Attention/Intensity" of the biological filter
        let sync_force = coupling_k * (aft_phase - self.state.phase).sin();
        self.state.update(dt, sync_force);

        // Update resonance score (cosine of phase difference)
        let resonance = (aft_phase - self.state.phase).cos();
        self.field_resonance = (resonance + 1.0) / 2.0;

        self.resonance_history.push(self.field_resonance);
        if self.resonance_history.len() > 100 {
            self.resonance_history.remove(0);
        }
    }

    /// Determine if the state is ready for Quantum Mirror (QMT) experience
    pub fn get_qmt_fidelity(&self) -> f32 {
        // High synchronization (resonance > 0.9) triggers experiential interface
        let avg_resonance: f32 = self.resonance_history.iter().sum::<f32>() 
            / self.resonance_history.len().max(1) as f32;
        
        avg_resonance * self.state.amplitude
    }
}
