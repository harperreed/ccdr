// ABOUTME: Encoding detection utilities for VCard file processing.
// ABOUTME: Handles BOM detection and character encoding identification for robust parsing.

/// Supported character encodings for VCard files
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Encoding {
    Utf8,
    Utf16Le,
    Utf16Be,
    Windows1252,
    Iso8859_1,
}

/// Encoding detector with configurable confidence threshold
pub struct EncodingDetector {
    pub confidence_threshold: f32,
}

impl EncodingDetector {
    /// Create a new encoding detector with default confidence threshold
    pub fn new() -> Self {
        Self {
            confidence_threshold: 0.8,
        }
    }

    /// Detect encoding from byte order mark (BOM) prefix
    ///
    /// Checks for common BOM patterns:
    /// - UTF-8: 0xEF 0xBB 0xBF
    /// - UTF-16 LE: 0xFF 0xFE
    /// - UTF-16 BE: 0xFE 0xFF
    ///
    /// Falls back to UTF-8 if no BOM detected
    pub fn detect_prefix(bytes: &[u8]) -> Encoding {
        if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
            // UTF-8 BOM
            Encoding::Utf8
        } else if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
            // UTF-16 Little Endian BOM
            Encoding::Utf16Le
        } else if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
            // UTF-16 Big Endian BOM
            Encoding::Utf16Be
        } else {
            // Default to UTF-8 when no BOM detected
            Encoding::Utf8
        }
    }
}

impl Default for EncodingDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_utf8_bom() {
        let bytes = [0xEF, 0xBB, 0xBF, b'H', b'e', b'l', b'l', b'o'];
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf8);
    }

    #[test]
    fn test_detect_utf16le_bom() {
        let bytes = [0xFF, 0xFE, 0x48, 0x00, 0x65, 0x00]; // "He" in UTF-16 LE
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf16Le);
    }

    #[test]
    fn test_detect_utf16be_bom() {
        let bytes = [0xFE, 0xFF, 0x00, 0x48, 0x00, 0x65]; // "He" in UTF-16 BE
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf16Be);
    }

    #[test]
    fn test_detect_no_bom_defaults_to_utf8() {
        let bytes = [b'H', b'e', b'l', b'l', b'o'];
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf8);
    }

    #[test]
    fn test_detect_empty_bytes_defaults_to_utf8() {
        let bytes = [];
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf8);
    }

    #[test]
    fn test_detect_partial_bom_utf8() {
        let bytes = [0xEF, 0xBB]; // Incomplete UTF-8 BOM
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf8); // Should default to UTF-8
    }

    #[test]
    fn test_detect_partial_bom_utf16() {
        let bytes = [0xFF]; // Incomplete UTF-16 BOM
        let encoding = EncodingDetector::detect_prefix(&bytes);
        assert_eq!(encoding, Encoding::Utf8); // Should default to UTF-8
    }

    #[test]
    fn test_encoding_detector_new() {
        let detector = EncodingDetector::new();
        assert_eq!(detector.confidence_threshold, 0.8);
    }

    #[test]
    fn test_encoding_detector_default() {
        let detector = EncodingDetector::default();
        assert_eq!(detector.confidence_threshold, 0.8);
    }

    #[test]
    fn test_encoding_variants_debug() {
        let encodings = [
            Encoding::Utf8,
            Encoding::Utf16Le,
            Encoding::Utf16Be,
            Encoding::Windows1252,
            Encoding::Iso8859_1,
        ];

        for encoding in encodings.iter() {
            let debug_str = format!("{:?}", encoding);
            assert!(!debug_str.is_empty());
        }
    }
}
