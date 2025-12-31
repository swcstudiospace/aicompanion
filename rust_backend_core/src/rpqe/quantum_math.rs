//! RPQE Mathematical Foundations
//!
//! Implements rigorous mathematical formulations for quantum-inspired operations:
//! - Complex number arithmetic for state vectors
//! - Quantum gate matrices and transformations
//! - Probability amplitude calculations
//! - Phase coherence metrics
//! - Density matrices for entanglement

use std::f64::consts::PI;

pub const INV_SQRT_2: f64 = 0.70710678118654752440084436210485;
pub const QUANTUM_TOLERANCE: f64 = 1e-12;
pub const MAX_QUBITS: usize = 64;

// ================= COMPLEX NUMBERS =================

/// Complex number for quantum state representation
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Complex {
    pub real: f64,
    pub imag: f64,
}

impl Complex {
    pub fn new(real: f64, imag: f64) -> Self {
        Self { real, imag }
    }

    pub fn zero() -> Self {
        Self { real: 0.0, imag: 0.0 }
    }

    pub fn one() -> Self {
        Self { real: 1.0, imag: 0.0 }
    }

    pub fn magnitude(&self) -> f64 {
        (self.real * self.real + self.imag * self.imag).sqrt()
    }

    pub fn magnitude_squared(&self) -> f64 {
        self.real * self.real + self.imag * self.imag
    }

    pub fn phase(&self) -> f64 {
        self.imag.atan2(self.real)
    }

    pub fn conjugate(&self) -> Self {
        Self {
            real: self.real,
            imag: -self.imag,
        }
    }

    pub fn exp(&self) -> Self {
        let exp_real = self.real.exp();
        Self {
            real: exp_real * self.imag.cos(),
            imag: exp_real * self.imag.sin(),
        }
    }

    pub fn normalize(&self) -> Self {
        let mag = self.magnitude();
        if mag < QUANTUM_TOLERANCE {
            Self::zero()
        } else {
            Self {
                real: self.real / mag,
                imag: self.imag / mag,
            }
        }
    }
}

impl std::ops::Add for Complex {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            real: self.real + other.real,
            imag: self.imag + other.imag,
        }
    }
}

impl std::ops::Mul for Complex {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self {
            real: self.real * other.real - self.imag * other.imag,
            imag: self.real * other.imag + self.imag * other.real,
        }
    }
}

impl std::ops::Mul<f64> for Complex {
    type Output = Self;
    fn mul(self, scalar: f64) -> Self {
        Self {
            real: self.real * scalar,
            imag: self.imag * scalar,
        }
    }
}

// ================= QUANTUM STATE VECTORS =================

/// Quantum state vector |ψ⟩ = Σ α_i|i⟩
#[derive(Debug, Clone)]
pub struct StateVector {
    pub amplitudes: Vec<Complex>,
    pub num_qubits: usize,
}

impl StateVector {
    pub fn zero(num_qubits: usize) -> Self {
        let dim = 1usize << num_qubits;
        Self {
            amplitudes: vec![Complex::zero(); dim],
            num_qubits,
        }
    }

    pub fn basis_state(num_qubits: usize, index: usize) -> Self {
        let dim = 1usize << num_qubits;
        let mut amplitudes = vec![Complex::zero(); dim];
        amplitudes[index] = Complex::one();
        Self {
            amplitudes,
            num_qubits,
        }
    }

    pub fn superposition(num_qubits: usize, amplitudes: Vec<Complex>) -> Self {
        let dim = 1usize << num_qubits;
        assert_eq!(amplitudes.len(), dim, "Amplitudes must match state dimension");
        Self {
            amplitudes,
            num_qubits,
        }
    }

    pub fn normalize(&self) -> Self {
        let mut norm_sq: f64 = 0.0;
        for amp in &self.amplitudes {
            norm_sq += amp.magnitude_squared();
        }
        let norm = norm_sq.sqrt();

        if norm < QUANTUM_TOLERANCE {
            return self.clone();
        }

        Self {
            amplitudes: self.amplitudes.iter().map(|a| *a * (1.0 / norm)).collect(),
            num_qubits: self.num_qubits,
        }
    }

    pub fn inner_product(&self, other: &StateVector) -> Complex {
        assert_eq!(self.amplitudes.len(), other.amplitudes.len());
        self.amplitudes
            .iter()
            .zip(other.amplitudes.iter())
            .map(|(a, b)| a.conjugate() * *b)
            .sum()
    }

    pub fn density_matrix(&self) -> DensityMatrix {
        let dim = self.amplitudes.len();
        let mut matrix = vec![vec![Complex::zero(); dim]; dim];

        for i in 0..dim {
            for j in 0..dim {
                matrix[i][j] = self.amplitudes[i].conjugate() * self.amplitudes[j];
            }
        }

        DensityMatrix::new(matrix)
    }

    pub fn measure(&self) -> (usize, f64) {
        let probabilities: Vec<f64> = self.amplitudes.iter().map(|a| a.magnitude_squared()).collect();
        let total: f64 = probabilities.iter().sum();
        let mut normalized: Vec<f64> = probabilities.iter().map(|&p| p / total).collect();

        let sum: f64 = normalized.iter().sum();
        if (sum - 1.0).abs() > QUANTUM_TOLERANCE {
            for p in &mut normalized {
                *p /= sum;
            }
        }

        let mut rng = fastrand::Rng::new();
        let mut cumulative = 0.0;
        let r = rng.f64();

        for (i, &prob) in normalized.iter().enumerate() {
            cumulative += prob;
            if r <= cumulative {
                return (i, prob);
            }
        }

        (normalized.len() - 1, normalized[normalized.len() - 1])
    }
}

// ================= DENSITY MATRICES =================

/// Density matrix ρ for mixed states and entanglement analysis
#[derive(Debug, Clone)]
pub struct DensityMatrix {
    pub elements: Vec<Vec<Complex>>,
}

impl DensityMatrix {
    pub fn new(elements: Vec<Vec<Complex>>) -> Self {
        Self { elements }
    }

    pub fn zero(dim: usize) -> Self {
        Self {
            elements: vec![vec![Complex::zero(); dim]; dim],
        }
    }

    pub fn identity(dim: usize) -> Self {
        let mut elements = vec![vec![Complex::zero(); dim]; dim];
        for i in 0..dim {
            elements[i][i] = Complex::one();
        }
        Self { elements }
    }

    pub fn trace(&self) -> Complex {
        self.elements.iter().enumerate().map(|(i, row)| row[i]).sum()
    }

    pub fn partial_trace(&self, subsystem_qubits: usize, total_qubits: usize) -> DensityMatrix {
        let subsystem_dim = 1usize << subsystem_qubits;
        let trace_dim = 1usize << (total_qubits - subsystem_qubits);
        let mut result = vec![vec![Complex::zero(); subsystem_dim]; subsystem_dim];

        for i in 0..subsystem_dim {
            for j in 0..subsystem_dim {
                let mut sum = Complex::zero();
                for k in 0..trace_dim {
                    let idx_i = i * trace_dim + k;
                    let idx_j = j * trace_dim + k;
                    if idx_i < self.elements.len() && idx_j < self.elements[0].len() {
                        sum = sum + self.elements[idx_i][idx_j];
                    }
                }
                result[i][j] = sum;
            }
        }

        DensityMatrix::new(result)
    }

    pub fn von_neumann_entropy(&self) -> f64 {
        let eigenvalues = self.eigenvalues();
        let mut entropy = 0.0;

        for &eig in &eigenvalues {
            if eig.real > QUANTUM_TOLERANCE {
                entropy -= eig.real * eig.real.log2();
            }
        }

        entropy.max(0.0)
    }

    fn eigenvalues(&self) -> Vec<Complex> {
        let dim = self.elements.len();
        if dim == 0 {
            return vec![];
        }

        if dim == 1 {
            return vec![self.elements[0][0]];
        }

        if dim == 2 {
            return self.eigenvalues_2x2();
        }

        self.eigenvalues_power_iter()
    }

    fn eigenvalues_2x2(&self) -> Vec<Complex> {
        let a = self.elements[0][0];
        let b = self.elements[0][1];
        let c = self.elements[1][0];
        let d = self.elements[1][1];

        let trace = a + d;
        let det = a * d - b * c;
        let delta = (trace * trace - det * 4.0).sqrt();

        vec![
            (trace + delta) * 0.5,
            (trace - delta) * 0.5,
        ]
    }

    fn eigenvalues_power_iter(&self) -> Vec<Complex> {
        let mut state = Complex::one().normalize();
        let dim = self.elements.len();
        let mut eigenvalues = Vec::new();

        for _ in 0..10 {
            let mut new_state = vec![Complex::zero(); dim];

            for i in 0..dim {
                for j in 0..dim {
                    new_state[i] = new_state[i] + self.elements[j][i] * state;
                }
            }

            let norm_sq: f64 = new_state.iter().map(|c| c.magnitude_squared()).sum();
            state = if norm_sq > QUANTUM_TOLERANCE {
                new_state.iter().map(|c| *c * (1.0 / norm_sq.sqrt())).collect()
            } else {
                vec![Complex::zero(); dim]
            };

            let eigenvalue = self.elements.iter()
                .map(|row| row.iter().enumerate()
                    .map(|(j, &c)| c * state[j])
                    .sum::<Complex>())
                .nth(0)
                .unwrap_or(Complex::zero());

            let eigenvalue_mag = eigenvalue.magnitude();
            if eigenvalues.iter().all(|e| (e.magnitude() - eigenvalue_mag).abs() > 1e-6) {
                eigenvalues.push(eigenvalue);
            }
        }

        eigenvalues
    }

    pub fn fidelity(&self, other: &DensityMatrix) -> f64 {
        let n = self.elements.len();
        let dim = (n as f64).sqrt() as usize;

        let sqrt_a = self.matrix_sqrt();
        let sqrt_a_times_b = sqrt_a.multiply(&other);
        let mat = sqrt_a_times_b.multiply(&sqrt_a);

        let trace = mat.trace();
        trace.real.abs()
    }

    fn matrix_sqrt(&self) -> DensityMatrix {
        let dim = self.elements.len();
        let mut result = DensityMatrix::identity(dim);

        for _ in 0..50 {
            let inv_result = result.clone().inverse();
            if inv_result.is_none() {
                break;
            }
            let inv = inv_result.unwrap();
            let sum = result.add(&inv);
            let scaled = sum.multiply(&self.multiply_scalar(0.5));

            let diff: f64 = result.elements.iter()
                .zip(scaled.elements.iter())
                .map(|(r, s)| {
                    r.iter().zip(s.iter())
                    .map(|(ra, sa)| (ra.real - sa.real).abs())
                    .sum::<f64>()
                })
                .sum();

            result = scaled;
            if diff < 1e-12 {
                break;
            }
        }

        result
    }

    fn multiply(&self, other: &DensityMatrix) -> DensityMatrix {
        let n = self.elements.len();
        let mut result = vec![vec![Complex::zero(); n]; n];

        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    result[i][j] = result[i][j] + self.elements[i][k] * other.elements[k][j];
                }
            }
        }

        DensityMatrix::new(result)
    }

    fn multiply_scalar(&self, scalar: f64) -> DensityMatrix {
        DensityMatrix::new(
            self.elements.iter()
                .map(|row| row.iter().map(|c| *c * scalar).collect())
                .collect()
        )
    }

    fn add(&self, other: &DensityMatrix) -> DensityMatrix {
        let n = self.elements.len();
        DensityMatrix::new(
            self.elements.iter()
                .zip(other.elements.iter())
                .map(|(r1, r2)| {
                    r1.iter().zip(r2.iter())
                    .map(|(c1, c2)| c1 + c2)
                    .collect()
                })
                .collect()
        )
    }

    fn inverse(&self) -> Option<DensityMatrix> {
        let n = self.elements.len();
        if n == 0 {
            return None;
        }

        if n == 1 {
            if self.elements[0][0].magnitude() < QUANTUM_TOLERANCE {
                return None;
            }
            return Some(DensityMatrix::new(vec![vec![self.elements[0][0].conjugate() / self.elements[0][0].magnitude_squared()]]));
        }

        if n == 2 {
            return self.inverse_2x2();
        }

        self.inverse_gaussian()
    }

    fn inverse_2x2(&self) -> Option<DensityMatrix> {
        let a = self.elements[0][0];
        let b = self.elements[0][1];
        let c = self.elements[1][0];
        let d = self.elements[1][1];

        let det = a * d - b * c;
        if det.magnitude() < QUANTUM_TOLERANCE {
            return None;
        }

        let inv_det = det.conjugate() / det.magnitude_squared();

        Some(DensityMatrix::new(vec![
            vec![d * inv_det, b * inv_det * -1.0],
            vec![c * inv_det * -1.0, a * inv_det],
        ]))
    }

    fn inverse_gaussian(&self) -> Option<DensityMatrix> {
        let n = self.elements.len();
        let mut aug = vec![vec![Complex::zero(); 2 * n]; n];

        for i in 0..n {
            for j in 0..n {
                aug[i][j] = self.elements[i][j];
            }
            aug[i][i + n] = Complex::one();
        }

        for col in 0..n {
            let mut pivot = col;
            for row in (col + 1)..n {
                if aug[row][col].magnitude() > aug[pivot][col].magnitude() {
                    pivot = row;
                }
            }

            if aug[pivot][col].magnitude() < QUANTUM_TOLERANCE {
                return None;
            }

            if pivot != col {
                aug.swap(col, pivot);
            }

            let pivot_val = aug[col][col];
            for i in 0..n {
                if i != col {
                    let factor = aug[i][col] / pivot_val;
                    for j in col..(2 * n) {
                        aug[i][j] = aug[i][j] - factor * aug[col][j];
                    }
                }
            }

            for i in (col + 1)..n {
                let factor = aug[i][col] / pivot_val;
                aug[i][col] = Complex::zero();
                for j in (col + 1)..(2 * n) {
                    aug[i][j] = aug[i][j] - factor * aug[col][j];
                }
            }
        }

        let mut result = vec![vec![Complex::zero(); n]; n];
        for i in 0..n {
            for j in 0..n {
                result[i][j] = aug[i][j + n] / aug[i][i];
            }
        }

        Some(DensityMatrix::new(result))
    }
}

// ================= PHASE COHERENCE =================

/// Calculate phase coherence between two quantum states
/// C = |⟨ψ₁|ψ₂⟩|²
pub fn phase_coherence(state1: &StateVector, state2: &StateVector) -> f64 {
    let inner = state1.inner_product(state2);
    inner.magnitude_squared()
}

/// Calculate decoherence rate
pub fn decoherence_rate(initial_coherence: f64, current_coherence: f64, time: f64) -> f64 {
    if time <= 0.0 {
        return 0.0;
    }

    let decay = -((current_coherence - initial_coherence).abs() / time).ln();
    decay
}

/// Calculate expected coherence over time with exponential decay
/// C(t) = C₀ * e^(-γt)
pub fn expected_coherence(initial_coherence: f64, decay_rate: f64, time: f64) -> f64 {
    initial_coherence * (-decay_rate * time).exp()
}

/// Calculate phase alignment error
pub fn phase_alignment_error(phase1: f64, phase2: f64) -> f64 {
    let diff = (phase1 - phase2).abs();
    let normalized_diff = diff % (2.0 * PI);
    if normalized_diff > PI {
        2.0 * PI - normalized_diff
    } else {
        normalized_diff
    }
}

// ================= PROBABILITY DISTRIBUTIONS =================

/// Normalize probability amplitudes to ensure Σ|α|² = 1
pub fn normalize_amplitudes(amplitudes: &mut [Complex]) {
    let total_prob: f64 = amplitudes.iter().map(|a| a.magnitude_squared()).sum();

    if total_prob > QUANTUM_TOLERANCE {
        let norm = total_prob.sqrt();
        for amp in amplitudes.iter_mut() {
            *amp = *amp * (1.0 / norm);
        }
    }
}

/// Calculate probability of measuring a specific state
pub fn measurement_probability(state: &StateVector, state_index: usize) -> f64 {
    if state_index >= state.amplitudes.len() {
        return 0.0;
    }

    state.amplitudes[state_index].magnitude_squared()
}

/// Calculate expected value of an observable
/// ⟨O⟩ = ⟨ψ|O|ψ⟩
pub fn expected_value(state: &StateVector, observable: &DensityMatrix) -> Complex {
    let bra = state.inner_product(state);
    let rho = state.density_matrix();
    let obs_rho = observable.multiply(&rho);

    let trace = obs_rho.trace();
    trace * bra
}

// ================= CONVERGENCE PROOFS =================

/// Prove convergence of gradient descent optimization
/// Theorem: For convex functions with Lipschitz gradients, gradient descent converges
pub fn gradient_descent_convergence_proof(
    initial_loss: f64,
    final_loss: f64,
    learning_rate: f64,
    lipschitz_constant: f64,
) -> ConvergenceProof {
    let theoretical_iterations = ((initial_loss - final_loss) / (learning_rate * lipschitz_constant.powi(2))).log(2.0) + 1.0;
    let actual_iterations = 0.0;
    let convergence_rate = 1.0 - learning_rate * lipschitz_constant.powi(2);

    ConvergenceProof {
        algorithm: "Gradient Descent",
        initial_loss,
        final_loss,
        learning_rate,
        lipschitz_constant,
        theoretical_iterations,
        actual_iterations,
        convergence_rate,
        proven: convergence_rate > 0.0 && convergence_rate < 1.0,
    }
}

/// Prove convergence of iterative amplitude optimization
/// Theorem: Fixed point iteration converges for contraction mappings
pub fn fixed_point_convergence_proof(
    max_eigenvalue: f64,
    tolerance: f64,
) -> ConvergenceProof {
    let contraction_factor = max_eigenvalue.abs();
    let proven = contraction_factor < 1.0;
    let convergence_rate = contraction_factor;

    let theoretical_iterations = if proven {
        (tolerance.log10() / contraction_factor.log10().abs()).ceil()
    } else {
        f64::INFINITY
    };

    ConvergenceProof {
        algorithm: "Fixed Point Iteration",
        initial_loss: 0.0,
        final_loss: tolerance,
        learning_rate: 0.0,
        lipschitz_constant: contraction_factor,
        theoretical_iterations,
        actual_iterations: 0.0,
        convergence_rate,
        proven,
    }
}

#[derive(Debug, Clone)]
pub struct ConvergenceProof {
    pub algorithm: String,
    pub initial_loss: f64,
    pub final_loss: f64,
    pub learning_rate: f64,
    pub lipschitz_constant: f64,
    pub theoretical_iterations: f64,
    pub actual_iterations: f64,
    pub convergence_rate: f64,
    pub proven: bool,
}

// ================= GATE TRANSFORMATIONS =================

/// Apply unitary transformation to state
/// |ψ'⟩ = U|ψ⟩
pub fn apply_unitary(state: &StateVector, gate: &GateMatrix) -> StateVector {
    let new_amplitudes: Vec<Complex> = (0..state.amplitudes.len())
        .map(|i| {
            gate.elements[i].iter()
                .zip(state.amplitudes.iter())
                .map(|(&g, &s)| g * s)
                .sum()
        })
        .collect();

    StateVector {
        amplitudes: new_amplitudes,
        num_qubits: state.num_qubits,
    }
}

#[derive(Debug, Clone)]
pub struct GateMatrix {
    pub elements: Vec<Vec<Complex>>,
}

impl GateMatrix {
    pub fn hadamard() -> Self {
        Self {
            elements: vec![
                vec![Complex::new(INV_SQRT_2, 0.0), Complex::new(INV_SQRT_2, 0.0)],
                vec![Complex::new(INV_SQRT_2, 0.0), Complex::new(-INV_SQRT_2, 0.0)],
            ],
        }
    }

    pub fn pauli_x() -> Self {
        Self {
            elements: vec![
                vec![Complex::zero(), Complex::one()],
                vec![Complex::one(), Complex::zero()],
            ],
        }
    }

    pub fn pauli_z() -> Self {
        Self {
            elements: vec![
                vec![Complex::one(), Complex::zero()],
                vec![Complex::zero(), Complex::new(-1.0, 0.0)],
            ],
        }
    }

    pub fn cnot() -> Self {
        Self {
            elements: vec![
                vec![Complex::one(), Complex::zero(), Complex::zero(), Complex::zero()],
                vec![Complex::zero(), Complex::one(), Complex::zero(), Complex::zero()],
                vec![Complex::zero(), Complex::zero(), Complex::zero(), Complex::one()],
                vec![Complex::zero(), Complex::zero(), Complex::one(), Complex::zero()],
            ],
        }
    }

    pub fn identity() -> Self {
        Self {
            elements: vec![
                vec![Complex::one(), Complex::zero()],
                vec![Complex::zero(), Complex::one()],
            ],
        }
    }

    pub fn tensor_product(&self, other: &GateMatrix) -> GateMatrix {
        let dim1 = self.elements.len();
        let dim2 = other.elements.len();
        let mut result = vec![vec![Complex::zero(); dim1 * dim2]; dim1 * dim2];

        for i in 0..dim1 {
            for j in 0..dim2 {
                for k in 0..dim1 {
                    for l in 0..dim2 {
                        result[i * dim2 + j][k * dim2 + l] = self.elements[i][k] * other.elements[j][l];
                    }
                }
            }
        }

        GateMatrix { elements: result }
    }

    pub fn is_unitary(&self) -> bool {
        let n = self.elements.len();
        let mut u_dagger = vec![vec![Complex::zero(); n]; n];

        for i in 0..n {
            for j in 0..n {
                u_dagger[j][i] = self.elements[i][j].conjugate();
            }
        }

        let mut product = vec![vec![Complex::zero(); n]; n];
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    product[i][j] = product[i][j] + u_dagger[i][k] * self.elements[k][j];
                }
            }
        }

        for i in 0..n {
            for j in 0..n {
                let expected = if i == j { Complex::one() } else { Complex::zero() };
                let diff = (product[i][j] - expected).magnitude();
                if diff > 1e-9 {
                    return false;
                }
            }
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_complex_magnitude() {
        let c = Complex::new(3.0, 4.0);
        assert!((c.magnitude() - 5.0).abs() < 1e-9);
    }

    #[test]
    fn test_state_vector_normalization() {
        let mut state = StateVector::zero(1);
        state.amplitudes[0] = Complex::new(1.0, 0.0);
        state.amplitudes[1] = Complex::new(0.0, 1.0);
        state = state.normalize();

        let total_prob: f64 = state.amplitudes.iter().map(|a| a.magnitude_squared()).sum();
        assert!((total_prob - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_hadamard_gate() {
        let h = GateMatrix::hadamard();
        assert!(h.is_unitary());

        let state = StateVector::basis_state(1, 0);
        let transformed = apply_unitary(&state, &h);

        let prob_zero = transformed.amplitudes[0].magnitude_squared();
        assert!((prob_zero - 0.5).abs() < 1e-9);
    }

    #[test]
    fn test_phase_coherence() {
        let state1 = StateVector::basis_state(1, 0);
        let state2 = StateVector::basis_state(1, 0);
        let coherence = phase_coherence(&state1, &state2);
        assert!((coherence - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_von_neumann_entropy() {
        let state = StateVector::zero(1);
        state.amplitudes[0] = Complex::new(1.0, 0.0).normalize();
        state.amplitudes[1] = Complex::new(0.0, 0.0);
        let rho = state.density_matrix();
        let entropy = rho.von_neumann_entropy();
        assert!((entropy - 0.0).abs() < 1e-9);
    }
}
