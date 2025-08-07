use serde::{Deserialize, Serialize};
use std::fs;
use anyhow::Result;

#[derive(Serialize, Deserialize, Debug)]
pub struct Document {
    pub paragraphs: Vec<String>,
}

impl Document {
    /// Creates a new, empty Document.
    pub fn new() -> Self {
        Document {
            paragraphs: Vec::new(),
        }
    }

    /// Adds a new paragraph (a line of text) to the document.
    pub fn add_paragraph(&mut self, text: &str) {
        self.paragraphs.push(text.to_string());
    }

    /// Saves the document to a file at the given path.
    /// The document is serialized into a pretty-printed JSON format.
    pub fn save(&self, path: &str) -> Result<()> {
        // Serialize the Document struct into a JSON string.
        let json_data = serde_json::to_string_pretty(self)?;
        
        // Write the JSON string to the specified file.
        fs::write(path, json_data)?;
        
        Ok(())
    }

    /// Loads a document from a file at the given path.
    /// It reads the file, and deserializes the JSON content into a Document struct.
    pub fn load(path: &str) -> Result<Self> {
        // Read the entire content of the file into a string.
        let json_data = fs::read_to_string(path)?;
        
        // Deserialize the JSON string back into a Document struct.
        let document = serde_json::from_str(&json_data)?;
        
        Ok(document)
    }
}
