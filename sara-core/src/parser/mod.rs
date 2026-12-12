//! Input parsers for reading documents into core structures.
//!
//! This module is the input adapter in the hexagonal architecture. It reads
//! various formats and fills core structures (`Item`, `Relationship`, etc.).
//!
//! Use [`InputFormat`] with [`parse_metadata`] or [`parse_document`] to parse
//! content without depending on format-specific functions.

mod frontmatter;
mod markdown;
mod yaml;

use std::path::Path;

#[doc(inline)]
pub use frontmatter::{
    FrontmatterEdit, extract_body, extract_frontmatter, frontmatter_entry, has_frontmatter,
    patch_frontmatter,
};
#[doc(inline)]
pub use markdown::extract_name_from_content;

pub(crate) use frontmatter::line_ending;

use crate::error::SaraError;
use crate::model::Item;

/// Supported input formats for document parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFormat {
    /// Markdown with YAML frontmatter.
    Markdown,
}

/// Parses content and extracts an [`Item`].
///
/// Dispatches to the appropriate format-specific parser based on `format`.
///
/// # Errors
///
/// Returns `SaraError` if the content cannot be parsed in the given format.
pub fn parse_metadata(
    content: &str,
    file_path: &Path,
    repository: &Path,
    format: InputFormat,
) -> Result<Item, SaraError> {
    match format {
        InputFormat::Markdown => markdown::parse_markdown_file(content, file_path, repository),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    use crate::schema::builtin;

    const SOLUTION_MD: &str = r#"---
id: "SOL-001"
type: solution
name: "Test Solution"
description: "A test solution"
is_refined_by:
  - "UC-001"
---
# Test Solution

Body content.
"#;

    #[test]
    fn test_parse_metadata_markdown() {
        let item = parse_metadata(
            SOLUTION_MD,
            &PathBuf::from("SOL-001.md"),
            &PathBuf::from("/repo"),
            InputFormat::Markdown,
        )
        .unwrap();

        assert_eq!(item.id.as_str(), "SOL-001");
        assert_eq!(item.item_type, builtin::SOLUTION);
        assert_eq!(item.name, "Test Solution");
        let is_refined_by: Vec<_> = item.relationship_ids(builtin::IS_REFINED_BY).collect();
        assert_eq!(is_refined_by.len(), 1);
        assert_eq!(is_refined_by[0].as_str(), "UC-001");
    }

    #[test]
    fn test_input_format_debug() {
        assert_eq!(format!("{:?}", InputFormat::Markdown), "Markdown");
    }
}
