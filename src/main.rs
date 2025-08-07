mod document;
mod editor;
mod viewer;

use anyhow::Result;
use std::env;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 3 {
        print_usage();
        return Ok(());
    }

    let command = &args[1];
    let filename = &args[2];

    match command.as_str() {
        "create" => {
            println!("Starting document editor... Type your content.");
            println!("Type ':wq' on a new line and press Enter to save and quit.");
            println!("----------------------------------------------------");

            let doc = editor::create_document()?;
            
            doc.save(filename)?;
            
            println!("\nDocument successfully saved to '{}'", filename);
        }
        "view" => {
            let doc = document::Document::load(filename)?;
            
            viewer::view_document(&doc);
        }
        _ => {
            println!("Error: Unknown command '{}'", command);
            print_usage();
        }
    }

    Ok(())
}

/// Prints the usage instructions for the command-line tool.
fn print_usage() {
    println!("\n--- Rust Document Viewer ---");
    println!("Usage:");
    println!("  word create <filename.json>   - Create a new document.");
    println!("  word view <filename.json>     - View an existing document.");
}
