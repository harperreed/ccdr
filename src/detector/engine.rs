// ABOUTME: Core detection engine types and async rule execution framework.
// ABOUTME: Handles issue severity classification, rule orchestration, and result aggregation.

use crate::index::ContactIndex;
use async_trait::async_trait;
use std::path::PathBuf;

/// Severity levels for detected issues, ordered from most to least critical
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum IssueSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

/// Information about an affected contact or file in a detected issue
#[derive(Debug, Clone)]
pub struct AffectedItem {
    pub file_path: PathBuf,
    pub card_index: Option<usize>,
    pub contact_name: Option<String>,
    pub contact_email: Option<String>,
}

/// A detected issue with severity, description, and affected items
#[derive(Debug, Clone)]
pub struct DetectedIssue {
    pub severity: IssueSeverity,
    pub description: String,
    pub affected_items: Vec<AffectedItem>,
    // TODO: Add id, type, metadata fields as needed
}

/// Async trait for detection rules that analyze contact indexes
#[async_trait]
pub trait DetectionRule: Send + Sync {
    /// Unique identifier for this rule
    fn id(&self) -> &str;

    /// Default severity level for issues detected by this rule
    fn severity(&self) -> IssueSeverity;

    /// Analyze the contact index and return detected issues
    async fn detect(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>>;
}

/// Detection engine that orchestrates rule execution
pub struct DetectionEngine {
    pub rules: Vec<Box<dyn DetectionRule>>,
}

impl DetectionEngine {
    /// Create a new detection engine with no rules
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Add a detection rule to the engine
    pub fn add_rule(&mut self, rule: Box<dyn DetectionRule>) {
        self.rules.push(rule);
    }

    /// Run all detection rules against the index and return sorted issues
    pub async fn run(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
        let mut all_issues = Vec::new();

        // Run rules sequentially for now
        for rule in &self.rules {
            let mut issues = rule.detect(index).await?;
            all_issues.append(&mut issues);
        }

        // Sort by severity (most critical first), then by description for stability
        all_issues.sort_by(|a, b| {
            a.severity
                .cmp(&b.severity)
                .then_with(|| a.description.cmp(&b.description))
        });

        Ok(all_issues)
    }
}

impl Default for DetectionEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::ContactIndex;
    use std::path::PathBuf;

    // Mock rule for testing
    struct MockRule {
        id: String,
        severity: IssueSeverity,
        issues: Vec<DetectedIssue>,
    }

    impl MockRule {
        fn new(id: &str, severity: IssueSeverity, issues: Vec<DetectedIssue>) -> Self {
            Self {
                id: id.to_string(),
                severity,
                issues,
            }
        }
    }

    #[async_trait]
    impl DetectionRule for MockRule {
        fn id(&self) -> &str {
            &self.id
        }

        fn severity(&self) -> IssueSeverity {
            self.severity.clone()
        }

        async fn detect(&self, _index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
            Ok(self.issues.clone())
        }
    }

    #[tokio::test]
    async fn test_detection_engine_new() {
        let engine = DetectionEngine::new();
        assert_eq!(engine.rules.len(), 0);
    }

    #[tokio::test]
    async fn test_detection_engine_default() {
        let engine = DetectionEngine::default();
        assert_eq!(engine.rules.len(), 0);
    }

    #[tokio::test]
    async fn test_detection_engine_empty_rules() {
        let engine = DetectionEngine::new();
        let index = ContactIndex::new();

        let issues = engine.run(&index).await.unwrap();
        assert_eq!(issues.len(), 0);
    }

    #[tokio::test]
    async fn test_detection_engine_single_rule() {
        let mut engine = DetectionEngine::new();

        let test_issue = DetectedIssue {
            severity: IssueSeverity::High,
            description: "Test issue".to_string(),
            affected_items: vec![AffectedItem {
                file_path: PathBuf::from("test.vcf"),
                card_index: Some(0),
                contact_name: Some("John Doe".to_string()),
                contact_email: Some("john@example.com".to_string()),
            }],
        };

        let mock_rule = MockRule::new("test-rule", IssueSeverity::High, vec![test_issue.clone()]);
        engine.add_rule(Box::new(mock_rule));

        let index = ContactIndex::new();
        let issues = engine.run(&index).await.unwrap();

        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].severity, IssueSeverity::High);
        assert_eq!(issues[0].description, "Test issue");
        assert_eq!(issues[0].affected_items.len(), 1);
    }

    #[tokio::test]
    async fn test_detection_engine_multiple_rules_sorting() {
        let mut engine = DetectionEngine::new();

        // Add rules that produce issues in non-sorted order
        let low_issue = DetectedIssue {
            severity: IssueSeverity::Low,
            description: "Low priority issue".to_string(),
            affected_items: vec![],
        };

        let high_issue = DetectedIssue {
            severity: IssueSeverity::High,
            description: "High priority issue".to_string(),
            affected_items: vec![],
        };

        let critical_issue = DetectedIssue {
            severity: IssueSeverity::Critical,
            description: "Critical issue".to_string(),
            affected_items: vec![],
        };

        // Add in reverse severity order to test sorting
        engine.add_rule(Box::new(MockRule::new(
            "low-rule",
            IssueSeverity::Low,
            vec![low_issue],
        )));
        engine.add_rule(Box::new(MockRule::new(
            "high-rule",
            IssueSeverity::High,
            vec![high_issue],
        )));
        engine.add_rule(Box::new(MockRule::new(
            "critical-rule",
            IssueSeverity::Critical,
            vec![critical_issue],
        )));

        let index = ContactIndex::new();
        let issues = engine.run(&index).await.unwrap();

        assert_eq!(issues.len(), 3);
        // Should be sorted by severity: Critical first, then High, then Low
        assert_eq!(issues[0].severity, IssueSeverity::Critical);
        assert_eq!(issues[1].severity, IssueSeverity::High);
        assert_eq!(issues[2].severity, IssueSeverity::Low);
    }

    #[tokio::test]
    async fn test_issue_severity_ordering() {
        // Test that severity ordering is correct (Critical < High < Medium < Low < Info)
        assert!(IssueSeverity::Critical < IssueSeverity::High);
        assert!(IssueSeverity::High < IssueSeverity::Medium);
        assert!(IssueSeverity::Medium < IssueSeverity::Low);
        assert!(IssueSeverity::Low < IssueSeverity::Info);
    }

    #[test]
    fn test_affected_item_debug() {
        let item = AffectedItem {
            file_path: PathBuf::from("test.vcf"),
            card_index: Some(0),
            contact_name: Some("John Doe".to_string()),
            contact_email: Some("john@example.com".to_string()),
        };

        let debug_str = format!("{:?}", item);
        assert!(debug_str.contains("test.vcf"));
        assert!(debug_str.contains("John Doe"));
        assert!(debug_str.contains("john@example.com"));
    }

    #[test]
    fn test_detected_issue_debug() {
        let issue = DetectedIssue {
            severity: IssueSeverity::Medium,
            description: "Test description".to_string(),
            affected_items: vec![],
        };

        let debug_str = format!("{:?}", issue);
        assert!(debug_str.contains("Medium"));
        assert!(debug_str.contains("Test description"));
    }
}
