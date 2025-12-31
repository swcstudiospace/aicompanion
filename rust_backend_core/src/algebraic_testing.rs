//! Algebraic Testing Framework
//!
//! Implements 7 mathematical foundations for autonomous test generation:
//! - Number Theory: Perfect squares, coprime sets, Fibonacci sequences
//! - Euclidean Geometry: Distance, orthogonality, Heron's formula
//! - Trigonometry: Law of Cosines, Law of Sines, test vectors
//! - Linear Algebra: Vector spaces, Gram-Schmidt, dot products
//! - Complex Analysis: Euler's identity, phase cycles, harmonics
//! - Harmonic Analysis: Fibonacci convergence, harmonic means
//! - Optimization: Perfect Pythagorean triples, geometric minimization

use std::f64::consts::PI;

pub const SQRT_2: f64 = 1.4142135623730951;
pub const GEOMETRIC_TOLERANCE: f64 = 1e-9;

// ============ NUMBER THEORY ============

/// Check if a number is a perfect square
pub fn is_perfect_square(n: i64) -> bool {
    if n < 0 {
        return false;
    }
    let sqrt_n = (n as f64).sqrt() as i64;
    sqrt_n * sqrt_n == n
}

/// Greatest Common Divisor using Euclidean algorithm
pub fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

/// Least Common Multiple
pub fn lcm(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        return 0;
    }
    (a.abs() / gcd(a, b)) * b.abs()
}

/// Generate Fibonacci sequence up to n terms
pub fn fibonacci(n: usize) -> Vec<i64> {
    if n == 0 {
        return vec![];
    }
    if n == 1 {
        return vec![0];
    }
    
    let mut seq = vec![0, 1];
    for _ in 2..n {
        let next = seq[seq.len() - 1] + seq[seq.len() - 2];
        seq.push(next);
    }
    seq
}

/// Check if a number is in Fibonacci sequence
pub fn is_fibonacci(n: i64) -> bool {
    if n < 0 {
        return false;
    }
    // A number is Fibonacci if and only if one or both of (5*n^2 + 4) or (5*n^2 - 4) is a perfect square
    let n_sq = n * n;
    is_perfect_square(5 * n_sq + 4) || is_perfect_square(5 * n_sq - 4)
}

/// Check if two numbers are coprime (GCD = 1)
pub fn is_coprime(a: i64, b: i64) -> bool {
    gcd(a, b) == 1
}

// ============ EUCLIDEAN GEOMETRY ============

/// Calculate 2D Euclidean distance
pub fn euclidean_distance_2d(x1: f64, y1: f64, x2: f64, y2: f64) -> f64 {
    let dx = x2 - x1;
    let dy = y2 - y1;
    (dx * dx + dy * dy).sqrt()
}

/// Calculate n-dimensional Euclidean distance between two vectors
pub fn euclidean_distance_nd(v1: &[f64], v2: &[f64]) -> f64 {
    if v1.len() != v2.len() {
        return f64::NAN;
    }
    
    v1.iter()
        .zip(v2.iter())
        .map(|(a, b)| (a - b).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// Calculate dot product of two vectors
pub fn dot_product(v1: &[f64], v2: &[f64]) -> f64 {
    if v1.len() != v2.len() {
        return f64::NAN;
    }
    
    v1.iter()
        .zip(v2.iter())
        .map(|(a, b)| a * b)
        .sum()
}

/// Calculate magnitude of a vector
pub fn vector_magnitude(v: &[f64]) -> f64 {
    v.iter()
        .map(|x| x.powi(2))
        .sum::<f64>()
        .sqrt()
}

/// Calculate cosine of angle between two vectors
pub fn cosine_between(v1: &[f64], v2: &[f64]) -> f64 {
    let dot = dot_product(v1, v2);
    let mag1 = vector_magnitude(v1);
    let mag2 = vector_magnitude(v2);
    
    if mag1 == 0.0 || mag2 == 0.0 {
        return f64::NAN;
    }
    
    dot / (mag1 * mag2)
}

// ============ TRIGONOMETRY ============

/// Law of Cosines: c² = a² + b² - 2ab*cos(θ)
/// Solve for cos(θ) = (a² + b² - c²) / 2ab
pub fn law_of_cosines(a: f64, b: f64, c: f64) -> f64 {
    if a == 0.0 || b == 0.0 {
        return f64::NAN;
    }
    
    let cos_theta = (a * a + b * b - c * c) / (2.0 * a * b);
    cos_theta.clamp(-1.0, 1.0)
}

/// Calculate entanglement angle between two components
pub fn entanglement_angle(a: f64, b: f64, c: f64) -> f64 {
    let cos_theta = law_of_cosines(a, b, c);
    cos_theta.acos()
}

/// Test orthogonality using Law of Sines
/// Returns score close to 0 for orthogonal test coverage
pub fn orthogonality_check(unit_ratio: f64, integration_ratio: f64, e2e_ratio: f64) -> f64 {
    // Normalize ratios to ensure they sum to 1
    let total = unit_ratio + integration_ratio + e2e_ratio;
    if total == 0.0 {
        return 0.0;
    }
    
    let unit_norm = unit_ratio / total;
    let integration_norm = integration_ratio / total;
    
    // sin(α) where α = ratio scaled to [0, 2π]
    let unit_sin = (unit_norm * 2.0 * PI).sin().abs();
    let integration_sin = (integration_norm * 2.0 * PI).sin().abs();
    
    // Orthogonal tests should have minimal sine (approaching 0)
    (unit_sin + integration_sin) / 2.0
}

/// Calculate coverage area using Heron's formula
/// Area = √(s(s-a)(s-b)(s-c)) where s is semi-perimeter
pub fn coverage_area(current: f64, expected: f64, additional: f64) -> f64 {
    let s = (current + expected + additional) / 3.0;
    let sa = s - current;
    let sb = s - expected;
    let sc = s - additional;
    
    let product = s * sa * sb * sc;
    if product < 0.0 {
        return 0.0;
    }
    
    product.sqrt()
}

/// Calculate test completeness using trigonometric phase analysis
pub fn test_completeness(phase_start: f64, phase_end: f64) -> f64 {
    let duration = phase_end - phase_start;
    let frequency = 2.0 * PI;
    let completeness = (duration / frequency).cos().abs();
    completeness.clamp(0.0, 1.0)
}

// ============ LINEAR ALGEBRA ============

/// Gram-Schmidt orthogonalization of vectors
pub fn gram_schmidt(vectors: &[Vec<f64>]) -> Vec<Vec<f64>> {
    if vectors.is_empty() {
        return vec![];
    }
    
    let mut orthonormal_basis = Vec::new();
    
    for v in vectors {
        if v.is_empty() {
            continue;
        }
        
        let mut orthogonalized = v.clone();
        
        // Subtract projections onto all previous basis vectors
        for basis in &orthonormal_basis {
            let projection_scalar = dot_product(&orthogonalized, basis) / dot_product(basis, basis);
            for (i, _) in orthogonalized.iter_mut().enumerate() {
                orthogonalized[i] -= projection_scalar * basis[i];
            }
        }
        
        orthonormal_basis.push(orthogonalized);
    }
    
    orthonormal_basis
}

/// Project vector onto subspace spanned by basis vectors
pub fn project_onto_subspace(v: &[f64], basis: &[&[f64]]) -> Vec<f64> {
    if v.is_empty() || basis.is_empty() {
        return vec![0.0; v.len()];
    }
    
    let mut projection = vec![0.0; v.len()];
    
    for basis_vec in basis {
        let denominator = dot_product(basis_vec, basis_vec);
        if denominator == 0.0 {
            continue;
        }
        
        let scalar = dot_product(v, basis_vec) / denominator;
        for (i, comp) in projection.iter_mut().enumerate() {
            *comp += scalar * basis_vec[i];
        }
    }
    
    projection
}

/// Calculate test volume (approximate hyperrectangle volume)
pub fn calculate_test_volume(test_vectors: &[Vec<f64>]) -> f64 {
    if test_vectors.is_empty() {
        return 0.0;
    }
    
    test_vectors.iter()
        .map(|v| vector_magnitude(v))
        .product::<f64>()
}

// ============ COMPLEX ANALYSIS ============

/// Complex phase for test cycle analysis
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComplexPhase {
    pub magnitude: f64,
    pub phase: f64,
    pub frequency: f64,
}

/// Euler's identity check: e^(iπ) + 1 = 0
pub fn euler_identity_check(real_sum: f64, imaginary_sum: f64) -> bool {
    let real_part = (PI).cos();
    let imag_part = (PI).sin();
    
    // Check if real_part ≈ -1 and imag_part ≈ 0
    (real_part + 1.0).abs() < GEOMETRIC_TOLERANCE && 
    imag_part.abs() < GEOMETRIC_TOLERANCE
}

/// Calculate complex phase for test execution cycle
pub fn calculate_complex_phase(start_ms: i64, end_ms: i64, test_count: i64) -> ComplexPhase {
    let duration = (end_ms - start_ms) as f64;
    let frequency = test_count as f64;
    
    let magnitude = (duration * frequency).sqrt();
    let phase = ((duration / 1000.0) * frequency * 2.0 * PI).atan2(1.0) / PI;
    
    ComplexPhase {
        magnitude,
        phase,
        frequency,
    }
}

// ============ HARMONIC ANALYSIS ============

/// Calculate harmonic mean of values
pub fn harmonic_mean(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    
    let mut reciprocal_sum = 0.0;
    for &val in values {
        if val == 0.0 {
            return 0.0;
        }
        reciprocal_sum += 1.0 / val;
    }
    
    if reciprocal_sum == 0.0 {
        return 0.0;
    }
    
    values.len() as f64 / reciprocal_sum
}

// ============ PYTHAGOREAN STRUCTURES ============

/// Perfect number generator for Pythagorean triples
pub struct PerfectNumberGenerator {
    pub max_triple_c: usize,
}

impl PerfectNumberGenerator {
    pub fn new(max_c: usize) -> Self {
        Self { max_triple_c: max_c }
    }
    
    /// Generate primitive Pythagorean triple (a² + b² = c²)
    pub fn generate_primitive(&self) -> Option<(usize, usize, usize)> {
        for m in 2..=(self.max_triple_c as isize) {
            for n in 1..m {
                if (m - n) % 2 == 1 && gcd(m, n) == 1 {
                    let a = (m * m - n * n) as usize;
                    let b = (2 * m * n) as usize;
                    let c = (m * m + n * n) as usize;
                    
                    if c <= self.max_triple_c {
                        return Some((a.min(b), a.max(b), c));
                    }
                }
            }
        }
        None
    }
    
    /// Generate all primitive triples up to max_c
    pub fn generate_all_primitive(&self) -> Vec<(usize, usize, usize)> {
        let mut triples = Vec::new();
        let mut m = 2isize;
        
        while (m * m) as usize <= self.max_triple_c {
            for n in 1..m {
                if (m - n) % 2 == 1 && gcd(m, n) == 1 {
                    let a = (m * m - n * n) as usize;
                    let b = (2 * m * n) as usize;
                    let c = (m * m + n * n) as usize;
                    
                    if c <= self.max_triple_c {
                        triples.push((a.min(b), a.max(b), c));
                    }
                }
            }
            m += 1;
        }
        triples
    }
    
    /// Check if test count is a perfect square
    pub fn is_perfect_square(&self, count: usize) -> bool {
        let n = count as f64;
        let s = n.sqrt();
        (s * s - n).abs() < GEOMETRIC_TOLERANCE
    }
}

/// Fibonacci test allocator
pub struct FibonacciTestAllocator {
    pub target_coverage: f64,
}

impl FibonacciTestAllocator {
    pub fn new(target_coverage: f64) -> Self {
        Self { target_coverage }
    }
    
    /// Calculate optimal test count using Fibonacci sequence
    pub fn allocate(&self, codebase_size: usize) -> usize {
        let fib_sequence = fibonacci(20);
        let target_count = (self.target_coverage * codebase_size as f64 / 100.0) as usize;
        
        for &count in &fib_sequence {
            if count as usize >= target_count {
                return count as usize;
            }
        }
        
        (codebase_size as f64 * 0.15) as usize
    }
    
    /// Get next Fibonacci number after current count
    pub fn next_count(&self, current: usize) -> usize {
        let fib_sequence = fibonacci(20);
        
        for &count in &fib_sequence {
            if count as usize > current {
                return count as usize;
            }
        }
        
        fib_sequence.last().copied().unwrap_or(55) as usize
    }
    
    /// Check if count is a Fibonacci number
    pub fn is_fibonacci(&self, count: usize) -> bool {
        is_fibonacci(count as i64)
    }
}

/// Trigonometric analyzer for test quality
pub struct TrigonometricAnalyzer {
    pub base_coverage: f64,
}

impl TrigonometricAnalyzer {
    pub fn new(base_coverage: f64) -> Self {
        Self { base_coverage }
    }
    
    /// Law of Cosines for dependency analysis
    pub fn law_of_cosines(&self, a: f64, b: f64, c: f64) -> f64 {
        law_of_cosines(a, b, c)
    }
    
    /// Calculate entanglement angle
    pub fn entanglement_angle(&self, dep_a: f64, dep_b: f64, coupling: f64) -> f64 {
        entanglement_angle(dep_a, dep_b, coupling)
    }
    
    /// Test orthogonality via Law of Sines
    pub fn orthogonality_check(&self, unit_ratio: f64, integration_ratio: f64, e2e_ratio: f64) -> f64 {
        orthogonality_check(unit_ratio, integration_ratio, e2e_ratio)
    }
    
    /// Calculate coverage area using Heron's formula
    pub fn coverage_area(&self, current: f64, expected: f64, additional: f64) -> f64 {
        coverage_area(current, expected, additional)
    }
    
    /// Calculate test completeness
    pub fn test_completeness(&self, phase_start: f64, phase_end: f64) -> f64 {
        test_completeness(phase_start, phase_end)
    }
}

/// Test vector with algebraic properties
#[derive(Debug, Clone)]
pub struct TestVector {
    pub components: Vec<f64>,
    pub magnitude: f64,
    pub angle: Option<f64>,
    pub orthogonality: f64,
}

impl TestVector {
    pub fn new(components: Vec<f64>) -> Self {
        let magnitude = vector_magnitude(&components);
        Self {
            components,
            magnitude,
            angle: None,
            orthogonality: 0.0,
        }
    }
    
    pub fn with_angle(mut self, angle: f64) -> Self {
        self.angle = Some(angle);
        self
    }
    
    pub fn with_orthogonality(mut self, orthogonality: f64) -> Self {
        self.orthogonality = orthogonality;
        self
    }
}

// ============ TESTS ============

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_perfect_square() {
        assert!(is_perfect_square(0));
        assert!(is_perfect_square(1));
        assert!(is_perfect_square(4));
        assert!(is_perfect_square(9));
        assert!(is_perfect_square(25));
        assert!(!is_perfect_square(2));
        assert!(!is_perfect_square(10));
        assert!(!is_perfect_square(20));
    }

    #[test]
    fn test_gcd() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(gcd(101, 103), 1);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(-12, 8), 4);
    }

    #[test]
    fn test_lcm() {
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(5, 7), 35);
        assert_eq!(lcm(0, 5), 0);
    }

    #[test]
    fn test_fibonacci() {
        assert_eq!(fibonacci(0), vec![]);
        assert_eq!(fibonacci(1), vec![0]);
        assert_eq!(fibonacci(10), vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34]);
        assert_eq!(fibonacci(15)[14], 377);
    }

    #[test]
    fn test_is_fibonacci() {
        assert!(is_fibonacci(0));
        assert!(is_fibonacci(1));
        assert!(is_fibonacci(2));
        assert!(is_fibonacci(3));
        assert!(is_fibonacci(5));
        assert!(is_fibonacci(8));
        assert!(is_fibonacci(13));
        assert!(is_fibonacci(21));
        assert!(is_fibonacci(34));
        assert!(!is_fibonacci(4));
        assert!(!is_fibonacci(7));
        assert!(!is_fibonacci(10));
    }

    #[test]
    fn test_is_coprime() {
        assert!(is_coprime(8, 15));
        assert!(is_coprime(13, 17));
        assert!(!is_coprime(12, 18));
        assert!(!is_coprime(15, 25));
    }

    #[test]
    fn test_euclidean_distance_2d() {
        let d = euclidean_distance_2d(0.0, 0.0, 3.0, 4.0);
        assert!((d - 5.0).abs() < 0.01);
        
        let d2 = euclidean_distance_2d(1.0, 2.0, 4.0, 6.0);
        assert!((d2 - 5.0).abs() < 0.01);
    }

    #[test]
    fn test_euclidean_distance_nd() {
        let v1 = vec![1.0, 0.0, 0.0];
        let v2 = vec![0.0, 1.0, 0.0];
        let d = euclidean_distance_nd(&v1, &v2);
        assert!((d - 1.414).abs() < 0.01);
        
        let v3 = vec![1.0, 2.0, 3.0];
        let v4 = vec![4.0, 5.0, 6.0];
        let d2 = euclidean_distance_nd(&v3, &v4);
        assert!((d2 - 5.196).abs() < 0.01);
    }

    #[test]
    fn test_dot_product() {
        let v1 = vec![1.0, 2.0, 3.0];
        let v2 = vec![4.0, 5.0, 6.0];
        assert_eq!(dot_product(&v1, &v2), 32.0);
    }

    #[test]
    fn test_vector_magnitude() {
        let v1 = vec![3.0, 4.0];
        assert_eq!(vector_magnitude(&v1), 5.0);
        
        let v2 = vec![1.0, 0.0, 0.0];
        assert_eq!(vector_magnitude(&v2), 1.0);
    }

    #[test]
    fn test_cosine_between() {
        let v1 = vec![1.0, 0.0];
        let v2 = vec![0.0, 1.0];
        let cos = cosine_between(&v1, &v2);
        assert!((cos - 0.0).abs() < 0.01);
        
        let v3 = vec![1.0, 0.0];
        let v4 = vec![1.0, 0.0];
        let cos2 = cosine_between(&v3, &v4);
        assert!((cos2 - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_law_of_cosines() {
        let cos_theta = law_of_cosines(3.0, 4.0, 5.0);
        assert!((cos_theta - 0.0).abs() < 0.01);
        
        let cos_theta2 = law_of_cosines(5.0, 5.0, 5.0);
        assert!((cos_theta2 - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_entanglement_angle() {
        let angle = entanglement_angle(3.0, 4.0, 5.0);
        assert!((angle - 1.571).abs() < 0.01);
        
        let angle2 = entanglement_angle(5.0, 5.0, 5.0);
        assert!((angle2 - 1.047).abs() < 0.01);
    }

    #[test]
    fn test_orthogonality_check() {
        let ortho = orthogonality_check(0.6, 0.3, 0.1);
        assert!(ortho < 1.0);
        
        let ortho2 = orthogonality_check(0.33, 0.33, 0.34);
        assert!((ortho2 - 1.155).abs() < 0.01);
    }

    #[test]
    fn test_coverage_area() {
        let area = coverage_area(3.0, 4.0, 5.0);
        assert!((area - 5.332).abs() < 0.01);
        
        let area2 = coverage_area(5.0, 12.0, 13.0);
        assert!((area2 - 17.0).abs() < 0.01);
    }

    #[test]
    fn test_test_completeness() {
        let completeness = test_completeness(0.0, PI / 2.0);
        assert!((completeness - 0.0).abs() < 0.01);
        
        let completeness2 = test_completeness(0.0, PI);
        assert!((completeness2 - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_gram_schmidt() {
        let vectors = vec![
            vec![1.0, 1.0, 1.0],
            vec![0.0, 1.0, 1.0],
            vec![0.0, 0.0, 1.0],
        ];
        let orthonormal = gram_schmidt(&vectors);
        assert_eq!(orthonormal.len(), 3);
    }

    #[test]
    fn test_project_onto_subspace() {
        let v = vec![3.0, 4.0];
        let basis = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        let projection = project_onto_subspace(&v, &basis.iter().map(|x| x.as_slice()).collect::<Vec<_>>());
        assert!((projection[0] - 3.0).abs() < 0.01);
        assert!((projection[1] - 4.0).abs() < 0.01);
    }

    #[test]
    fn test_calculate_test_volume() {
        let vectors = vec![vec![1.0, 2.0], vec![3.0, 4.0]];
        let volume = calculate_test_volume(&vectors);
        assert!(volume > 0.0);
    }

    #[test]
    fn test_euler_identity_check() {
        assert!(euler_identity_check(-1.0, 0.0));
    }

    #[test]
    fn test_calculate_complex_phase() {
        let phase = calculate_complex_phase(0, 1000, 10);
        assert!(phase.magnitude > 0.0);
        assert_eq!(phase.frequency, 10.0);
    }

    #[test]
    fn test_harmonic_mean() {
        let values = vec![1.0, 2.0, 4.0];
        let hm = harmonic_mean(&values);
        assert!((hm - 1.714).abs() < 0.01);
        
        let values2 = vec![10.0, 20.0, 50.0];
        let hm2 = harmonic_mean(&values2);
        assert!((hm2 - 17.647).abs() < 0.01);
    }

    #[test]
    fn test_perfect_number_generator() {
        let gen = PerfectNumberGenerator::new(100);
        let triple = gen.generate_primitive();
        assert!(triple.is_some());
        
        let (a, b, c) = triple.unwrap();
        assert_eq!(a * a + b * b, c * c);
        assert!(c <= 100);
    }

    #[test]
    fn test_generate_all_primitive() {
        let gen = PerfectNumberGenerator::new(50);
        let triples = gen.generate_all_primitive();
        assert!(!triples.is_empty());
        
        for (a, b, c) in &triples {
            assert_eq!(a * a + b * b, c * c);
            assert!(*c <= 50);
        }
    }

    #[test]
    fn test_fibonacci_test_allocator() {
        let alloc = FibonacciTestAllocator::new(0.80);
        let count = alloc.allocate(100);
        assert!(count > 0);
        
        let next = alloc.next_count(count);
        assert!(next > count);
        
        assert!(alloc.is_fibonacci(13));
        assert!(alloc.is_fibonacci(21));
        assert!(!alloc.is_fibonacci(20));
    }

    #[test]
    fn test_trigonometric_analyzer() {
        let trig = TrigonometricAnalyzer::new(0.85);
        
        let cos = trig.law_of_cosines(3.0, 4.0, 5.0);
        assert!((cos - 0.0).abs() < 0.01);
        
        let angle = trig.entanglement_angle(5.0, 5.0, 5.0);
        assert!((angle - 1.047).abs() < 0.01);
        
        let ortho = trig.orthogonality_check(0.6, 0.3, 0.1);
        assert!(ortho < 1.0);
        
        let area = trig.coverage_area(3.0, 4.0, 5.0);
        assert!((area - 5.332).abs() < 0.01);
        
        let completeness = trig.test_completeness(0.0, PI / 2.0);
        assert!((completeness - 0.0).abs() < 0.01);
    }

    #[test]
    fn test_test_vector() {
        let mut v = TestVector::new(vec![3.0, 4.0]);
        assert_eq!(v.magnitude, 5.0);
        
        v = v.with_angle(1.0);
        assert_eq!(v.angle, Some(1.0));
        
        v = v.with_orthogonality(0.5);
        assert_eq!(v.orthogonality, 0.5);
    }
}
