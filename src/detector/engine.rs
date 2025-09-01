// ABOUTME: Core detection engine types and async rule execution framework.
// ABOUTME: Handles issue severity classification, rule orchestration, and result aggregation.

use crate::index::ContactIndex;
use async_trait::async_trait;
use std::path::PathBuf;
use tracing::{error, warn};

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
    ///
    /// Returns an error if a rule with the same ID already exists
    pub fn add_rule(&mut self, rule: Box<dyn DetectionRule>) -> crate::Result<()> {
        let rule_id = rule.id();

        // Check for duplicate rule IDs
        if self.rules.iter().any(|r| r.id() == rule_id) {
            return Err(crate::error::CcdrError::Detection(format!(
                "Detection rule with ID '{}' already exists",
                rule_id
            )));
        }

        self.rules.push(rule);
        Ok(())
    }

    /// Run all detection rules against the index and return sorted issues
    ///
    /// Continues execution even if individual rules fail, logging errors for failed rules
    pub async fn run(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
        let mut all_issues = Vec::new();
        let mut failed_rules = 0;

        // Run rules sequentially for now, handling errors per rule
        for rule in &self.rules {
            match rule.detect(index).await {
                Ok(mut issues) => {
                    all_issues.append(&mut issues);
                }
                Err(e) => {
                    error!(
                        rule_id = rule.id(),
                        error = %e,
                        "Detection rule failed"
                    );
                    failed_rules += 1;
                }
            }
        }

        if failed_rules > 0 {
            warn!(
                failed_rules,
                total_rules = self.rules.len(),
                "Some detection rules failed during execution"
            );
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
        issues: Vec<DetectedIssue>,
    }

    impl MockRule {
        fn new(id: &str, issues: Vec<DetectedIssue>) -> Self {
            Self {
                id: id.to_string(),
                issues,
            }
        }
    }

    #[async_trait]
    impl DetectionRule for MockRule {
        fn id(&self) -> &str {
            &self.id
        }

        async fn detect(&self, _index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
            Ok(self.issues.clone())
        }
    }

    // Failing mock rule for error handling tests
    struct FailingMockRule {
        id: String,
        error_message: String,
    }

    impl FailingMockRule {
        fn new(id: &str, error_message: &str) -> Self {
            Self {
                id: id.to_string(),
                error_message: error_message.to_string(),
            }
        }
    }

    #[async_trait]
    impl DetectionRule for FailingMockRule {
        fn id(&self) -> &str {
            &self.id
        }

        async fn detect(&self, _index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
            Err(crate::error::CcdrError::Detection(
                self.error_message.clone(),
            ))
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

        let mock_rule = MockRule::new("test-rule", vec![test_issue.clone()]);
        engine.add_rule(Box::new(mock_rule)).unwrap();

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
        engine
            .add_rule(Box::new(MockRule::new("low-rule", vec![low_issue])))
            .unwrap();
        engine
            .add_rule(Box::new(MockRule::new("high-rule", vec![high_issue])))
            .unwrap();
        engine
            .add_rule(Box::new(MockRule::new(
                "critical-rule",
                vec![critical_issue],
            )))
            .unwrap();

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

    #[tokio::test]
    async fn test_rule_id_uniqueness_validation() {
        let mut engine = DetectionEngine::new();

        let rule1 = MockRule::new("duplicate-id", vec![]);
        let rule2 = MockRule::new("duplicate-id", vec![]);

        // First rule should succeed
        assert!(engine.add_rule(Box::new(rule1)).is_ok());

        // Second rule with same ID should fail
        let result = engine.add_rule(Box::new(rule2));
        assert!(result.is_err());

        if let Err(crate::error::CcdrError::Detection(msg)) = result {
            assert!(msg.contains("duplicate-id"));
            assert!(msg.contains("already exists"));
        } else {
            panic!("Expected Detection error");
        }
    }

    #[tokio::test]
    async fn test_error_handling_continues_execution() {
        let mut engine = DetectionEngine::new();

        let success_issue = DetectedIssue {
            severity: IssueSeverity::Info,
            description: "Success issue".to_string(),
            affected_items: vec![],
        };

        // Add a failing rule and a successful rule
        engine
            .add_rule(Box::new(FailingMockRule::new("failing-rule", "Test error")))
            .unwrap();
        engine
            .add_rule(Box::new(MockRule::new("success-rule", vec![success_issue])))
            .unwrap();

        let index = ContactIndex::new();
        let issues = engine.run(&index).await.unwrap();

        // Should get issues from successful rule despite failing rule
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].description, "Success issue");
    }

    #[tokio::test]
    async fn test_index_integration() {
        use crate::model::{
            Communications, Contact, ContactId, ContactIdentity, ContactMetadata, PropertyBag,
            SourceInfo, VCardVersion,
        };

        // Create a rule that actually uses the ContactIndex
        struct IndexUsingRule;

        #[async_trait]
        impl DetectionRule for IndexUsingRule {
            fn id(&self) -> &str {
                "index-user"
            }

            async fn detect(&self, index: &ContactIndex) -> crate::Result<Vec<DetectedIssue>> {
                let contact_count = index.len();
                if contact_count > 0 {
                    Ok(vec![DetectedIssue {
                        severity: IssueSeverity::Info,
                        description: format!("Found {} contacts", contact_count),
                        affected_items: vec![],
                    }])
                } else {
                    Ok(vec![])
                }
            }
        }

        let mut engine = DetectionEngine::new();
        engine.add_rule(Box::new(IndexUsingRule)).unwrap();

        // Test with empty index
        let empty_index = ContactIndex::new();
        let issues = engine.run(&empty_index).await.unwrap();
        assert_eq!(issues.len(), 0);

        // Test with populated index
        let mut populated_index = ContactIndex::new();
        let test_contact = Contact {
            id: ContactId::from_strs(&["test"]),
            source: SourceInfo {
                file_path: std::path::PathBuf::from("test.vcf"),
                card_index: 0,
                line_range: Some((0, 2)),
            },
            identity: ContactIdentity {
                full_name: Some("Test Contact".to_string()),
                ..Default::default()
            },
            communications: Communications::default(),
            metadata: ContactMetadata {
                version: VCardVersion::V3_0,
                property_count: 1,
                ..Default::default()
            },
            properties: PropertyBag::default(),
        };
        populated_index.add(test_contact);

        let issues = engine.run(&populated_index).await.unwrap();
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].description, "Found 1 contacts");
    }

    #[tokio::test]
    async fn test_multiple_rule_failures() {
        let mut engine = DetectionEngine::new();

        // Add multiple failing rules
        engine
            .add_rule(Box::new(FailingMockRule::new("fail1", "Error 1")))
            .unwrap();
        engine
            .add_rule(Box::new(FailingMockRule::new("fail2", "Error 2")))
            .unwrap();
        engine
            .add_rule(Box::new(FailingMockRule::new("fail3", "Error 3")))
            .unwrap();

        let index = ContactIndex::new();
        let issues = engine.run(&index).await.unwrap();

        // Should return empty results but not crash
        assert_eq!(issues.len(), 0);
    }
}
