use crate::document::Document;

/// Prints the contents of a given Document to the console.
pub fn view_document(doc: &Document) {
    println!("\n--- Document Start ---");
    
    // Check if the document has any content.
    if doc.paragraphs.is_empty() {
        println!("[This document is empty]");
    } else {
        // Iterate over each paragraph and print it.
        for paragraph in &doc.paragraphs {
            println!("{}", paragraph);
        }
    }
    
    println!("--- Document End ---\n");
}
