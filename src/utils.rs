use std::fs;

pub fn get_todos() -> Vec<String> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir("todos") {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    files.push(name.to_string());
                }
            }
        }
    }
    files
}
