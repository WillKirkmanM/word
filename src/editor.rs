use crate::document::Document;
use std::io::{self, BufRead};
use anyhow::Result;

/// Interactively creates a new document by reading lines from stdin.
///
/// The user can type multiple lines of text. To finish and save,
/// they must type `:wq` on a new line and press Enter.
pub fn create_document() -> Result<Document> {
    let mut doc = Document::new();
    let stdin = io::stdin();

    // Lock stdin to read lines efficiently.
    for line in stdin.lock().lines() {
        let line_content = line?;
        
        // Check for the "write and quit" command.
        if line_content.trim() == ":wq" {
            break; // Exit the loop to save the document.
        }
        
        // Add the line as a new paragraph to the document.
        doc.add_paragraph(&line_content);
    }

    Ok(doc)
}
