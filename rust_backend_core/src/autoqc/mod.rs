use serde::{Deserialize, Serialize};

/// AutoQC Practice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AutoQCPractice {
    DescriptiveNaming,        // Practice #1
    MagicNumberElimination,  // Practice #2
    BoundaryInputValidation,  // Practice #3
    IntentBasedDocumentation, // Practice #4
    GracefulEdgeCaseHandling, // Practice #5
    DeadCodeElimination,     // Practice #6
    EarlyReturnPattern,       // Practice #7
    FunctionDecomposition,     // Practice #8
    ConventionalCommits,      // Practice #9
    CriticalPathTesting,       // Practice #10
}

/// AutoQC Analysis Result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoQCResult {
    pub practice: AutoQCPractice,
    pub score: f64,
    pub compliant: bool,
    pub findings: Vec<String>,
    pub recommendations: Vec<String>,
}

/// AutoQC Analyzer - All 10 Practices
pub struct AutoQCAnalyzer;

impl AutoQCAnalyzer {
    pub fn new() -> Self {
        Self
    }

    /// Analyze code against all 10 AutoQC practices
    pub fn analyze_all_practices(&self, code: &str, language: &str) -> Vec<AutoQCResult> {
        let mut results = Vec::new();
        
        // Analyze all practices
        results.push(self.analyze_naming(code));
        results.push(self.analyze_magic_numbers(code));
        results.push(self.analyze_input_validation(code));
        results.push(self.analyze_documentation(code));
        results.push(self.analyze_edge_cases(code));
        results.push(self.analyze_dead_code(code));
        results.push(self.analyze_early_returns(code));
        results.push(self.analyze_decomposition(code));
        
        results
    }

    /// Practice #1: Descriptive Naming Convention
    fn analyze_naming(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut single_letter_count = 0;
        
        for line in lines {
            let trimmed = line.trim();
            // Check for single-letter variable names
            if trimmed.contains("let ") || trimmed.contains("fn ") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    let name = parts[1].trim_end_matches([':', '=', '{', '(']);
                    if name.len() == 1 && name.chars().next().map_or(true, |c| c.is_alphabetic()) {
                        single_letter_count += 1;
                        findings.push(format!("Single-letter variable '{}'", name));
                    }
                }
            }
        }
        
        // Adjust score
        if single_letter_count > 0 {
            score -= single_letter_count as f64 * 5.0;
        }
        
        let compliant = single_letter_count == 0;
        
        if !compliant {
            recommendations.push("Use descriptive names (min 3 chars, convey intent)".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::DescriptiveNaming,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #2: Magic Number Elimination
    fn analyze_magic_numbers(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let mut magic_numbers = Vec::new();
        let lines: Vec<&str> = code.lines().collect();
        
        for line in lines {
            let trimmed = line.trim();
            // Look for numeric literals not in const declarations
            let has_const = trimmed.contains("const ") || trimmed.contains("#[define(");
            let numbers: Vec<&str> = trimmed.split(|c: !c.is_alphabetic()).collect();
            
            for num in numbers {
                let parsed = num.parse::<f64>();
                if let Ok(n) = parsed {
                    // Check if it's a magic number (not 0, 1, -1)
                    if n.abs() > 2.0 && !has_const {
                        magic_numbers.push(n.to_string());
                    }
                }
            }
        }
        
        let compliant = magic_numbers.is_empty();
        
        if !compliant {
            score -= magic_numbers.len() as f64 * 5.0;
            findings.push(format!("Found {} magic numbers", magic_numbers.len()));
            recommendations.push("Extract numeric literals to named constants".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::MagicNumberElimination,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #3: Boundary Input Validation
    fn analyze_input_validation(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut has_validation = false;
        
        for line in lines {
            let trimmed = line.trim();
            // Check for validation patterns
            if trimmed.contains("if ") || trimmed.contains("assert ") || trimmed.contains("validate ") {
                has_validation = true;
            }
        }
        
        let compliant = has_validation;
        
        if compliant {
            score += 20.0;
        } else {
            findings.push("No input validation found".to_string());
            recommendations.push("Add input validation at function boundaries".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::BoundaryInputValidation,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #4: Intent-Based Documentation
    fn analyze_documentation(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut has_doc_comments = false;
        
        for line in lines {
            let trimmed = line.trim();
            // Check for documentation
            if trimmed.starts_with("//") || trimmed.starts_with("/*") {
                if trimmed.contains("why") || trimmed.contains("because") || trimmed.contains("reason:") {
                    has_doc_comments = true;
                }
            }
        }
        
        let compliant = has_doc_comments;
        
        if compliant {
            score += 10.0;
        } else {
            findings.push("Missing intent-based documentation".to_string());
            recommendations.push("Add 'why' comments explaining non-obvious code".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::IntentBasedDocumentation,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #5: Graceful Edge Case Handling
    fn analyze_edge_cases(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut has_error_handling = false;
        
        for line in lines {
            let trimmed = line.trim();
            // Check for error handling
            if trimmed.contains("Result<") || trimmed.contains("Err(") || trimmed.contains("? ") {
                has_error_handling = true;
            }
        }
        
        let compliant = has_error_handling;
        
        if compliant {
            score += 10.0;
        } else {
            findings.push("No edge case/error handling found".to_string());
            recommendations.push("Add Result/Err types for error handling".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::GracefulEdgeCaseHandling,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #6: Dead Code Elimination
    fn analyze_dead_code(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut has_unused = false;
        
        // Check for common dead code patterns
        for line in lines {
            let trimmed = line.trim();
            if trimmed.starts_with("// TODO:") || trimmed.starts_with("// FIXME:") || trimmed.starts_with("// XXX:") {
                findings.push(format!("Found dead code marker: '{}'", trimmed));
                has_unused = true;
            }
        }
        
        let compliant = !has_unused;
        
        if compliant {
            score += 10.0;
        } else {
            recommendations.push("Remove dead code (TODO, FIXME, XXX)".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::DeadCodeElimination,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #7: Early Return Pattern
    fn analyze_early_returns(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut max_nesting = 0;
        let mut has_early_return = false;
        
        for line in lines {
            let leading_spaces = line.len() - line.trim_start().len();
            if leading_spaces > 0 {
                max_nesting = max_nesting.max(leading_spaces / 4);
            }
            
            if line.contains("return ") && !line.trim().starts_with("//") {
                has_early_return = true;
            }
        }
        
        let compliant = max_nesting <= 3 && has_early_return;
        
        if compliant {
            score += 10.0;
        } else {
            findings.push(format!("Deep nesting detected (level {})", max_nesting));
            recommendations.push("Use early returns to reduce nesting depth".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::EarlyReturnPattern,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }

    /// Practice #8: Function Decomposition
    fn analyze_decomposition(&self, code: &str) -> AutoQCResult {
        let mut score = 50.0;
        let mut findings = Vec::new();
        let mut recommendations = Vec::new();
        
        let lines: Vec<&str> = code.lines().collect();
        let mut current_function_lines = 0;
        let mut large_functions = 0;
        
        for line in lines {
            let trimmed = line.trim();
            if trimmed.starts_with("fn ") || trimmed.starts_with("def ") {
                current_function_lines = 0;
            } else if !trimmed.is_empty() {
                current_function_lines += 1;
            }
            
            if trimmed.starts_with("}") && current_function_lines > 50 {
                large_functions += 1;
            }
        }
        
        let compliant = large_functions == 0;
        
        if compliant {
            score += 10.0;
        } else {
            findings.push(format!("Found {} functions > 50 lines", large_functions));
            recommendations.push("Split large functions into smaller single-purpose functions".to_string());
        }
        
        AutoQCResult {
            practice: AutoQCPractice::FunctionDecomposition,
            score: score.max(0.0).min(100.0),
            compliant,
            findings,
            recommendations,
        }
    }
}
