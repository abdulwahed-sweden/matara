//! Technical identifiers for versioned source material.

use crate::value::Value;

/// Metadata for one publisher-issued revision. The source ID stays the same
/// across revisions. The edition is a display label; the revision is an ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceRevision<'a> {
    pub id: &'a str,
    pub kind: &'a str,
    pub authority: &'a str,
    pub edition: &'a str,
    pub language: &'a str,
    pub url: &'a str,
    pub revision: &'a str,
}

impl<'a> SourceRevision<'a> {
    pub fn passage(&self, locator: &'a str) -> PassageRef<'a> {
        PassageRef {
            source_id: self.id,
            revision: self.revision,
            locator,
        }
    }

    pub fn value(&self) -> Value {
        Value::object([
            ("id", self.id.into()),
            ("kind", self.kind.into()),
            ("authority", self.authority.into()),
            ("edition", self.edition.into()),
            ("language", self.language.into()),
            ("url", self.url.into()),
            ("revision", self.revision.into()),
        ])
    }
}

/// Identifies a specific passage within a specific revision of a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassageRef<'a> {
    pub source_id: &'a str,
    pub revision: &'a str,
    pub locator: &'a str,
}

impl PassageRef<'_> {
    pub fn value(&self) -> Value {
        Value::object([
            ("source_id", self.source_id.into()),
            ("revision", self.revision.into()),
            ("locator", self.locator.into()),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn passage_identity_includes_source_revision_and_locator() {
        let source = SourceRevision {
            id: "example",
            kind: "reference",
            authority: "Example publisher",
            edition: "2025",
            language: "sv",
            url: "https://example.org/reference",
            revision: "1",
        };
        let passage = source.passage("Chapter 1");
        let revised = SourceRevision {
            revision: "2",
            ..source
        };
        assert_eq!(passage, source.passage("Chapter 1"));
        assert_ne!(passage, revised.passage("Chapter 1"));
        assert_ne!(passage, source.passage("Chapter 2"));
        assert_ne!(
            passage,
            SourceRevision {
                id: "other",
                ..source
            }
            .passage("Chapter 1")
        );
        assert_eq!(
            passage.value().get("revision"),
            source.value().get("revision")
        );
    }
}
