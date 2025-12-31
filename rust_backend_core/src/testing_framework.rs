use std::path::Path;
use std::collections::HashMap;
use std::fs;
use std::sync::{Arc, RwLock};

/// Pythagorean-based Test Count Calculator
/// For code with n files, relationships, and complexity c
/// Required tests = a² + b² - c (geometric relationship)
pub struct TestPythagorean {
    pub file_count: usize,
    pub relationship_complexity: f64,
    pub base_coverage: f64,
    pub perfect_generator: Option<super::algebraic_testing::PerfectNumberGenerator>,
    pub fibonacci_allocator: Option<super::algebraic_testing::FibonacciTestAllocator>,
    pub trigonometric: Option<super::algebraic_testing::TrigonometricAnalyzer>,
}

impl TestPythagorean {
    pub fn new() -> Self {
        Self {
            file_count: 0,
            relationship_complexity: 1.0,
            base_coverage: 0.8,
            perfect_generator: None,
            fibonacci_allocator: None,
            trigonometric: None,
        }
    }
    
    /// Set perfect number generator
    pub fn set_perfect_generator(&mut self, max_c: usize) {
        self.perfect_generator = Some(super::algebraic_testing::PerfectNumberGenerator::new(max_c));
    }
    
    /// Set Fibonacci allocator
    pub fn set_fibonacci_allocator(&mut self, target_coverage: f64) {
        self.fibonacci_allocator = Some(super::algebraic_testing::FibonacciTestAllocator::new(target_coverage));
    }
    
    /// Set trigonometric analyzer
    pub fn set_trigonometric(&mut self, base_coverage: f64) {
        self.trigonometric = Some(super::algebraic_testing::TrigonometricAnalyzer::new(base_coverage));
    }
    
    pub fn calculate_required_tests(&self) -> usize {
        // c² = a² + b² where:
        // c = required tests (hypotenuse)
        // a = file_count × 2 (files need unit + integration tests)
        // b = relationship_complexity × base_coverage
        
        let a = (self.file_count as f64) * 2.0;
        let b = self.relationship_complexity * self.base_coverage;
        
        let c_squared = (a * a) + (b * b);
        let c = c_squared.sqrt().ceil() as usize;
        
        c
    }

    pub fn analyze_codebase(&mut self, root_path: &Path) {
        self.file_count = 0;
        self.relationship_complexity = 1.0;
        self.base_coverage = 0.8;
        
        // Recursively count files
        self.count_files_recursive(root_path);
        
        // Calculate complexity based on file relationships
        self.calculate_complexity(root_path);
    }

    fn count_files_recursive(&mut self, path: &Path) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries {
                if let Ok(file_type) = entry.file_type() {
                    if file_type.is_file() {
                        self.file_count += 1;
                    }
                }
                
                let entry_path = path.join(&entry);
                if entry_path.is_dir() {
                    self.count_files_recursive(&mut entry_path);
                }
            }
        }
    }

    fn calculate_complexity(&mut self, root_path: &Path) {
        // Count unique functions, classes, modules
        let mut function_count = 0;
        let mut class_count = 0;
        let mut module_count = 0;
        
        self.analyze_files_for_metrics(root_path, &mut function_count, &mut class_count, &mut module_count);
        
        // Complexity = (functions × 1.5) + (classes × 2) + (modules × 1)
        let function_complexity = function_count as f64 * 1.5;
        let class_complexity = class_count as f64 * 2.0;
        let module_complexity = module_count as f64;
        
        self.relationship_complexity = function_complexity + class_complexity + module_complexity;
        
        // Base coverage = 0.8 default, increases with complexity
        self.base_coverage = 0.8 + (self.relationship_complexity / 1000.0).min(0.2);
    }

    fn analyze_files_for_metrics(&self, path: &Path, f_count: &mut usize, c_count: &mut usize, m_count: &mut usize) {
        if let Ok(entries) = fs::read_dir(path) {
            for entry in entries {
                if entry.file_type().is_file() {
                    if let Some(ext) = entry.path().extension() {
                        match ext.to_str().to_lowercase().as_str() {
                            "py" | "rs" | "ex" => {
                                // Count functions/classes/modules
                                if let Ok(content) = fs::read_to_string(&entry.path()) {
                                    self.count_code_elements(&content, f_count, c_count, m_count);
                                }
                            }
                            _ => {}
                        }
                    }
                } else if let Ok(entry_path) = entry.path().canonicalize() {
                    if entry_path.is_dir() {
                        self.analyze_files_for_metrics(&entry_path, f_count, c_count, m_count);
                    }
                }
            }
        }
    }

    fn count_code_elements(&self, content: &str, f_count: &mut usize, c_count: &mut usize, m_count: &mut usize) {
        // Count functions (f*)
        *f_count += content.matches("fn ").count();
        *f_count += content.matches("def ").count();
        *f_count += content.matches(r"\s+\w+\s*\(").count();
        
        // Count classes (c*)
        *c_count += content.matches("class ").count();
        *c_count += content.matches("impl ").count();
        *c_count += content.matches("struct ").count();
        
        // Count modules (m*)
        *m_count += content.matches("module ").count();
        *m_count += content.matches(r"#\[mod\s+").count();
    }

    pub fn generate_test_plan(&self) -> TestPlan {
        let required_tests = self.calculate_required_tests();
        
        // Algorithmic distribution: 60% unit, 30% integration, 10% e2e
        let unit_tests = (required_tests as f64 * 0.6).ceil() as usize;
        let integration_tests = (required_tests as f64 * 0.3).ceil() as usize;
        let e2e_tests = (required_tests as f64 * 0.1).ceil() as usize;
        
        TestPlan {
            total_tests: required_tests,
            unit_tests,
            integration_tests,
            e2e_tests,
            pythagorean: self.clone(),
            algorithmic_complexity: self.relationship_complexity,
        }
    }
    
    /// Calculate optimal test count with multiple algebraic algorithms
    pub fn optimal_test_count(&self, base_count: usize, file_count: usize) -> TestPlan {
        let mut total_tests = 0;
        let mut unit_tests = 0;
        let mut integration_tests = 0;
        let mut e2e_tests = 0;
        
        // 1. Perfect number optimization (bonus)
        if let Some(ref gen) = &self.perfect_generator {
            if let Some((a, b, _c)) = gen.generate_primitive() {
                // Perfect triples get bonus multiplier
                total_tests += 3;
                unit_tests += 1;
                integration_tests += 1;
            }
        }
        
        // 2. Fibonacci allocation
        if let Some(ref alloc) = &self.fibonacci_allocator {
            let fib_count = alloc.allocate(file_count);
            unit_tests += fib_count;
            integration_tests += (fib_count / 2);
        }
        
        // 3. Original Pythagorean calculation
        total_tests = self.calculate_required_tests();
        
        TestPlan {
            total_tests: total_tests.max(unit_tests + total_tests),
            unit_tests: unit_tests.max(total_tests / 2),
            integration_tests: integration_tests.max(total_tests / 3),
            e2e_tests: e2e_tests.max((total_tests / 10).ceil() as usize),
            pythagorean: self.clone(),
            algorithmic_complexity: 0.85, // Increased due to multiple algorithms
        }
    }
    
    /// Generate test code with algebraic annotations
    pub fn generate_algebraic_tests(&self, file_path: &str, test_count: usize) -> String {
        let comment = if let Some(ref gen) = &self.perfect_generator {
            let triple = gen.generate_primitive();
            if let Some((a, b, c)) = triple {
                format!("#alg:triple ({},{},{})", a, b, c)
            } else {
                "#alg:fornameofpythagora c = √(a² + b²) - Basic formula".to_string()
            }
        } else {
            "#alg:fornameofpythagora c = √(a² + b²) - Basic formula".to_string()
        };
        
        format!(
            r#"# Auto-generated test for {file_path}
#
# Test count: {test_count}
# {comment}

import pytest
from {module_name} import *

def test_{module_name}(code_sample: str):
    """Test generated code with algebraic derivation"""
    # Test implementation
    result = calculate_result(code_sample)
    assert result is not None, "Implementation should pass"

def calculate_result(code_sample: str) -> Optional[str]:
    """Calculate expected result with algebraic comments"""
    # Parse test to extract algebraic formula
    # Return expected result based on mathematical derivation
    pass
"#,
            file_path = file_path.replace('.', "_"),
            module_name = file_path.replace('.', "_"),
            test_count = test_count,
            comment = comment
        )
    }
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TestPlan {
    pub total_tests: usize,
    pub unit_tests: usize,
    pub integration_tests: usize,
    pub e2e_tests: usize,
    pub pythagorean: TestPythagorean,
    pub algorithmic_complexity: f64,
}
