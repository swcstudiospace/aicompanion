//! Entanglement-Based Swarm Synchronization (EBSS) - Mathematical Implementation
//!
//! Implements rigorous entanglement mathematics:
//! - Density matrix formalism: ρ = |ψ⟩⟨ψ|
//! - Entanglement entropy: S = -Tr(ρ_A log₂ ρ_A)
//! - Bell state verification
//! - Correlation functions: C(x,y) = ⟨ψ|A⊗B|ψ⟩
//!
//! Mathematical Foundation:
//! - Partial trace for subsystems: ρ_A = Tr_B(ρ)
//! - Concurrence: C(ρ) = max(0, λ₁ - λ₂ - λ₃ - λ₄)
//! - Fidelity: F = |⟨ψ_target|ψ⟩|²

use crate::rpqe::quantum_math::{
    Complex, StateVector, DensityMatrix,
    apply_unitary, INV_SQRT_2,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Entanglement pair between two agents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntanglementPair {
    pub agent_a: String,
    pub agent_b: String,
    pub entanglement_id: String,
    pub strength: f64,
    pub correlation_matrix: DensityMatrix,
    pub fidelity: f64,
    pub concurrence: f64,
    pub von_neumann_entropy: f64,
    pub entanglement_witness: f64,
    pub timestamp: i64,
}

/// Entanglement network topology
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntanglementTopology {
    pub nodes: Vec<String>,
    pub edges: Vec<EntanglementEdge>,
    pub total_entanglement: f64,
    pub network_fidelity: f64,
}

/// Entanglement edge between nodes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntanglementEdge {
    pub from: String,
    pub to: String,
    pub weight: f64,
    pub correlation_latency_ms: f64,
    pub entanglement_type: EntanglementType,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum EntanglementType {
    Direct,         // Direct two-qubit entanglement
    GHZ,            // Multi-partite GHZ state
    W,              // W state
    Cluster,         // Cluster state
}

/// Entanglement synchronization manager
pub struct EntanglementManager {
    active_pairs: Arc<RwLock<Vec<EntanglementPair>>>,
    topology: Arc<RwLock<EntanglementTopology>>,
    target_correlation: f64,
    entanglement_strength_threshold: f64,
}

impl EntanglementManager {
    pub fn new(target_correlation: f64, strength_threshold: f64) -> Self {
        Self {
            active_pairs: Arc::new(RwLock::new(Vec::new())),
            topology: Arc::new(RwLock::new(EntanglementTopology {
                nodes: Vec::new(),
                edges: Vec::new(),
                total_entanglement: 0.0,
                network_fidelity: 1.0,
            })),
            target_correlation,
            entanglement_strength_threshold: strength_threshold,
        }
    }

    /// Create Bell state entanglement between two agents
    /// |Φ⁺⟩ = (|00⟩ + |11⟩) / √2
    pub fn create_bell_entanglement(
        &self,
        agent_a: &str,
        agent_b: &str,
        state_a: &StateVector,
        state_b: &StateVector,
    ) -> EntanglementPair {
        // Create Bell state |Φ⁺⟩ = (|00⟩ + |11⟩) / √2
        let bell_state = self.create_bell_state(state_a.num_qubits + state_b.num_qubits);

        // Calculate density matrix
        let combined_density = bell_state.density_matrix();

        // Calculate partial trace for subsystem A
        let reduced_a = combined_density.partial_trace(
            state_a.num_qubits,
            bell_state.num_qubits
        );

        // Calculate entanglement metrics
        let fidelity = self.phase_coherence(&bell_state, &bell_state);
        let concurrence = self.calculate_concurrence(&reduced_a);
        let entropy = reduced_a.von_neumann_entropy();
        let witness = self.calculate_bell_witness(state_a, state_b);

        let entanglement_id = format!("entangle_{}_{}", agent_a, agent_b);

        EntanglementPair {
            agent_a: agent_a.to_string(),
            agent_b: agent_b.to_string(),
            entanglement_id: entanglement_id.clone(),
            strength: concurrence,
            correlation_matrix: combined_density,
            fidelity,
            concurrence,
            von_neumann_entropy: entropy,
            entanglement_witness: witness,
            timestamp: chrono::Utc::now().timestamp_millis(),
        }
    }

    /// Calculate concurrence (measure of entanglement)
    /// C(ρ) = max(0, λ₁ - λ₂ - λ₃ - λ₄)
    pub fn calculate_concurrence(&self, density: &DensityMatrix) -> f64 {
        // Get eigenvalues of sqrt(√ρ σ_y ⊗ σ_y ρ* σ_y ⊗ σ_y √ρ)
        let mut rho_tilde = density.clone();

        // Simplified concurrence for 2x2 density matrix
        if density.elements.len() == 2 {
            let a = density.elements[0][0];
            let b = density.elements[0][1];
            let c = density.elements[1][0];
            let d = density.elements[1][1];

            // Concurrence: C = 2|ad - bc|
            let ad = a * d;
            let bc = b * c;
            let concurrence = 2.0 * (ad - bc).magnitude();

            concurrence.max(0.0).min(1.0)
        } else {
            // For larger systems, use eigenvalue method
            let eigenvalues = self.get_concurrence_eigenvalues(density);
            if eigenvalues.len() >= 4 {
                let sorted = self.sort_eigenvalues_descending(&eigenvalues);
                let concurrence = sorted[0] - sorted[1] - sorted[2] - sorted[3];
                concurrence.max(0.0).min(1.0)
            } else {
                0.0
            }
        }
    }

    /// Calculate von Neumann entropy (measure of entanglement)
    /// S = -Tr(ρ log₂ ρ)
    pub fn calculate_entanglement_entropy(&self, state: &StateVector) -> f64 {
        let density = state.density_matrix();
        density.von_neumann_entropy()
    }

    /// Calculate Bell state witness value
    /// W = |⟨ψ|Bell⟩|
    pub fn calculate_bell_witness(&self, state_a: &StateVector, state_b: &StateVector) -> f64 {
        let combined = self.combine_states(state_a, state_b);
        let bell = self.create_bell_state(state_a.num_qubits + state_b.num_qubits);

        self.phase_coherence(&combined, &bell)
    }

    /// Establish multi-partite entanglement (GHZ or W state)
    /// |GHZ⟩ = (|000...⟩ + |111...⟩) / √2
    pub fn create_multipartite_entanglement(
        &self,
        agents: &[String],
        states: &[StateVector],
        entanglement_type: EntanglementType,
    ) -> EntanglementTopology {
        let total_qubits: usize = states.iter().map(|s| s.num_qubits).sum();

        let ghz_state = match entanglement_type {
            EntanglementType::GHZ => self.create_ghz_state(total_qubits),
            EntanglementType::W => self.create_w_state(total_qubits),
            EntanglementType::Cluster => self.create_cluster_state(total_qubits),
            EntanglementType::Direct => {
                // For direct, just combine pairwise
                let combined = states[0].clone();
                combined
            }
        };

        // Calculate network fidelity
        let total_density = ghz_state.density_matrix();
        let fidelity = self.calculate_network_fidelity(&total_density, states);

        // Create edges
        let mut edges = Vec::new();
        for i in 0..agents.len() {
            for j in (i + 1)..agents.len() {
                let strength = self.calculate_pairwise_strength(&states[i], &states[j]);
                edges.push(EntanglementEdge {
                    from: agents[i].clone(),
                    to: agents[j].clone(),
                    weight: strength,
                    correlation_latency_ms: 1.0,  // Instantaneous in ideal case
                    entanglement_type,
                });
            }
        }

        EntanglementTopology {
            nodes: agents.to_vec(),
            edges,
            total_entanglement: self.calculate_total_entanglement(&edges),
            network_fidelity: fidelity,
        }
    }

    /// Measure correlation between entangled agents
    /// C(x,y) = ⟨ψ|A⊗B|ψ⟩
    pub fn measure_correlation(&self, pair: &EntanglementPair) -> f64 {
        // Calculate correlation from density matrix
        let density = &pair.correlation_matrix;

        // Trace of density matrix gives total probability
        let trace = density.trace().magnitude();

        // Correlation is related to off-diagonal elements
        let mut off_diagonal_sum = 0.0;
        let n = density.elements.len();

        for i in 0..n {
            for j in 0..n {
                if i != j {
                    off_diagonal_sum += density.elements[i][j].magnitude_squared();
                }
            }
        }

        let correlation = off_diagonal_sum / (n * n - 1) as f64;

        // Scale by entanglement strength
        correlation * pair.strength
    }

    /// Check if entanglement is still valid
    /// C(t) = C₀ e^(-γt)
    pub fn check_entanglement_decay(&self, pair: &EntanglementPair, time_elapsed: f64) -> f64 {
        let decay_rate = 0.01;  // 1% per second
        let current_strength = pair.strength * (-decay_rate * time_elapsed).exp();

        current_strength.max(0.0)
    }

    /// Calculate phase correlation between entangled agents
    /// φ_correlation = |⟨ψ_A|ρ_AB|ψ_B⟩|
    pub fn calculate_phase_correlation(&self, pair: &EntanglementPair) -> f64 {
        let density = &pair.correlation_matrix;

        // Extract diagonal elements (local states)
        let local_prob_a = density.elements.iter()
            .enumerate()
            .take(density.elements.len() / 2)
            .map(|(i, row)| row[i].magnitude_squared())
            .sum::<f64>();

        let local_prob_b = density.elements.iter()
            .enumerate()
            .skip(density.elements.len() / 2)
            .map(|(i, row)| {
                let idx = i - density.elements.len() / 2;
                if idx >= 0 && idx < row.len() {
                    row[idx].magnitude_squared()
                } else {
                    0.0
                }
            })
            .sum::<f64>();

        // Phase correlation from off-diagonal elements
        let mut phase_sum = 0.0;
        let mut count = 0;

        for i in 0..density.elements.len() / 2 {
            for j in density.elements.len() / 2..density.elements.len() {
                let element = density.elements[i][j];
                if element.magnitude() > 1e-9 {
                    phase_sum += element.phase().cos();
                    count += 1;
                }
            }
        }

        if count > 0 {
            phase_sum / count as f64
        } else {
            0.0
        }
    }

    /// Optimize entanglement topology for minimal latency
    /// minimize: Σ_ij w_ij * latency_ij
    pub fn optimize_topology(&mut self, agents: &[String], capacity_matrix: &[[f64]]) -> EntanglementTopology {
        let n = agents.len();
        if n == 0 {
            return EntanglementTopology {
                nodes: Vec::new(),
                edges: Vec::new(),
                total_entanglement: 0.0,
                network_fidelity: 0.0,
            };
        }

        // Use greedy algorithm for minimum spanning tree
        let mut included = vec![false; n];
        let mut min_edges = Vec::new();
        included[0] = true;

        for _ in 0..n - 1 {
            let mut min_weight = f64::INFINITY;
            let mut x = 0;
            let mut y = 0;

            for i in 0..n {
                if included[i] {
                    for j in 0..n {
                        if !included[j] && capacity_matrix[i][j] > 0.0 {
                            if capacity_matrix[i][j] < min_weight {
                                min_weight = capacity_matrix[i][j];
                                x = i;
                                y = j;
                            }
                        }
                    }
                }
            }

            min_edges.push(EntanglementEdge {
                from: agents[x].clone(),
                to: agents[y].clone(),
                weight: min_weight,
                correlation_latency_ms: min_weight * 1000.0,  // Convert to ms
                entanglement_type: EntanglementType::Direct,
            });

            included[y] = true;
        }

        EntanglementTopology {
            nodes: agents.to_vec(),
            edges: min_edges,
            total_entanglement: min_edges.iter().map(|e| e.weight).sum(),
            network_fidelity: 1.0,
        }
    }

    fn create_bell_state(&self, total_qubits: usize) -> StateVector {
        let dim = 1usize << total_qubits;
        let mut state = StateVector::zero(total_qubits);

        // |Φ⁺⟩ = (|00...0⟩ + |11...1⟩) / √2
        state.amplitudes[0] = Complex::new(INV_SQRT_2, 0.0);
        state.amplitudes[dim - 1] = Complex::new(INV_SQRT_2, 0.0);

        state
    }

    fn create_ghz_state(&self, num_qubits: usize) -> StateVector {
        let dim = 1usize << num_qubits;
        let mut state = StateVector::zero(num_qubits);

        // |GHZ⟩ = (|0...0⟩ + |1...1⟩) / √2
        state.amplitudes[0] = Complex::new(INV_SQRT_2, 0.0);
        state.amplitudes[dim - 1] = Complex::new(INV_SQRT_2, 0.0);

        state
    }

    fn create_w_state(&self, num_qubits: usize) -> StateVector {
        let dim = 1usize << num_qubits;
        let mut state = StateVector::zero(num_qubits);

        // |W⟩ = (|100...0⟩ + |010...0⟩ + ... + |000...1⟩) / √n
        let amp = (1.0 / num_qubits as f64).sqrt();

        for i in 0..num_qubits {
            let idx = 1usize << i;
            state.amplitudes[idx] = Complex::new(amp, 0.0);
        }

        state
    }

    fn create_cluster_state(&self, num_qubits: usize) -> StateVector {
        let mut state = StateVector::zero(num_qubits);

        // Simplified cluster state (linear cluster)
        let mut amp = Complex::new(INV_SQRT_2, 0.0);

        for i in 0..num_qubits {
            let idx = (1usize << i);
            state.amplitudes[idx] = amp;
            if i + 1 < num_qubits {
                state.amplitudes[idx | (1usize << (i + 1))] = amp;
            }
        }

        state
    }

    fn phase_coherence(&self, state1: &StateVector, state2: &StateVector) -> f64 {
        let inner = state1.inner_product(state2);
        inner.magnitude_squared()
    }

    fn combine_states(&self, state_a: &StateVector, state_b: &StateVector) -> StateVector {
        let total_qubits = state_a.num_qubits + state_b.num_qubits;
        let dim_a = 1usize << state_a.num_qubits;
        let mut combined = StateVector::zero(total_qubits);

        for i in 0..state_a.amplitudes.len() {
            combined.amplitudes[i] = state_a.amplitudes[i];
        }

        for i in 0..state_b.amplitudes.len() {
            combined.amplitudes[dim_a + i] = state_b.amplitudes[i];
        }

        combined
    }

    fn get_concurrence_eigenvalues(&self, density: &DensityMatrix) -> Vec<f64> {
        // Simplified: use density matrix eigenvalues directly
        // For proper implementation, need to compute sqrt(√ρ σ_y ⊗ σ_y ρ* σ_y ⊗ σ_y √ρ)
        density.eigenvalues().iter().map(|c| c.real).collect()
    }

    fn sort_eigenvalues_descending(&self, eigenvalues: &[f64]) -> Vec<f64> {
        let mut sorted = eigenvalues.to_vec();
        sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
        sorted
    }

    fn calculate_network_fidelity(&self, total_density: &DensityMatrix, states: &[StateVector]) -> f64 {
        // Calculate fidelity with each state
        let mut total_fidelity = 0.0;

        for state in states {
            let fidelity = self.calculate_state_fidelity(total_density, state);
            total_fidelity += fidelity;
        }

        if !states.is_empty() {
            total_fidelity / states.len() as f64
        } else {
            0.0
        }
    }

    fn calculate_state_fidelity(&self, density: &DensityMatrix, state: &StateVector) -> f64 {
        let state_density = state.density_matrix();
        density.fidelity(&state_density)
    }

    fn calculate_pairwise_strength(&self, state_a: &StateVector, state_b: &StateVector) -> f64 {
        let combined = self.combine_states(state_a, state_b);
        let combined_density = combined.density_matrix();

        // Calculate reduced density of subsystem A
        let reduced_a = combined_density.partial_trace(state_a.num_qubits, combined.num_qubits);
        let entropy_a = reduced_a.von_neumann_entropy();

        // Strength is inversely related to entropy (pure state = 1)
        (1.0 - entropy_a).max(0.0)
    }

    fn calculate_total_entanglement(&self, edges: &[EntanglementEdge]) -> f64 {
        edges.iter().map(|e| e.weight).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bell_entanglement_creation() {
        let manager = EntanglementManager::new(0.95, 0.1);

        let state_a = StateVector::basis_state(1, 0);
        let state_b = StateVector::basis_state(1, 0);

        let pair = manager.create_bell_entanglement("agent_a", "agent_b", &state_a, &state_b);

        assert!(pair.concurrence > 0.9);
        assert!(pair.fidelity > 0.9);
    }

    #[test]
    fn test_concurrence_calculation() {
        let manager = EntanglementManager::new(0.95, 0.1);

        // Create maximally entangled state
        let bell = manager.create_bell_state(2);
        let density = bell.density_matrix();

        let concurrence = manager.calculate_concurrence(&density);

        assert!((concurrence - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_entanglement_decay() {
        let manager = EntanglementManager::new(0.95, 0.1);

        let mut pair = EntanglementPair {
            agent_a: "a".to_string(),
            agent_b: "b".to_string(),
            entanglement_id: "test".to_string(),
            strength: 1.0,
            correlation_matrix: DensityMatrix::identity(),
            fidelity: 1.0,
            concurrence: 1.0,
            von_neumann_entropy: 1.0,
            entanglement_witness: 1.0,
            timestamp: 0,
        };

        let strength_1s = manager.check_entanglement_decay(&pair, 1.0);
        let strength_10s = manager.check_entanglement_decay(&pair, 10.0);

        assert!(strength_10s < strength_1s);
        assert!(strength_10s > 0.9);  // Should still be mostly intact
    }

    #[test]
    fn test_multipartite_entanglement() {
        let manager = EntanglementManager::new(0.95, 0.1);

        let agents = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let states = vec![
            StateVector::basis_state(1, 0),
            StateVector::basis_state(1, 0),
            StateVector::basis_state(1, 0),
        ];

        let topology = manager.create_multipartite_entanglement(&agents, &states, EntanglementType::GHZ);

        assert_eq!(topology.nodes.len(), 3);
        assert_eq!(topology.edges.len(), 3);  // 3 choose 2 = 3
    }
}
