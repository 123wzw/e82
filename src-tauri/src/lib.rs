use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Serialize, Deserialize)]
pub struct MarkdownFile {
    pub name: String,
    pub path: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TagInfo {
    pub name: String,
    pub count: usize,
}

#[derive(Debug, Deserialize)]
struct FrontMatter {
    tags: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchMatch {
    pub file_path: String,
    pub file_name: String,
    pub line_number: usize,
    pub line_content: String,
    pub match_start: usize,
    pub match_end: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SearchResult {
    pub matches: Vec<SearchMatch>,
    pub total_files: usize,
}

fn parse_front_matter(content: &str) -> Vec<String> {
    if !content.starts_with("---\n") {
        return Vec::new();
    }

    let end_pos = content[3..].find("\n---\n");
    if end_pos.is_none() {
        return Vec::new();
    }

    let yaml_content = &content[3..3 + end_pos.unwrap()];
    match serde_yaml::from_str::<FrontMatter>(yaml_content) {
        Ok(fm) => fm.tags.unwrap_or_default(),
        Err(_) => Vec::new(),
    }
}

fn extract_tags_from_file(file_path: &PathBuf) -> Vec<String> {
    if let Ok(content) = fs::read_to_string(file_path) {
        parse_front_matter(&content)
    } else {
        Vec::new()
    }
}

#[tauri::command]
fn list_markdown_files(dir_path: String) -> Result<Vec<MarkdownFile>, String> {
    let mut files = Vec::new();
    let path = PathBuf::from(&dir_path);

    if !path.exists() {
        return Err(format!("目录不存在: {}", dir_path));
    }

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext == "md" {
                    if let (Some(name), Some(path_str)) = (
                        path.file_name().and_then(|n| n.to_str()),
                        path.to_str(),
                    ) {
                        let tags = extract_tags_from_file(&path.to_path_buf());
                        files.push(MarkdownFile {
                            name: name.to_string(),
                            path: path_str.to_string(),
                            tags,
                        });
                    }
                }
            }
        }
    }

    files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(files)
}

#[tauri::command]
fn read_file_content(file_path: String) -> Result<String, String> {
    fs::read_to_string(&file_path)
        .map_err(|e| format!("读取文件失败: {}", e))
}

#[tauri::command]
fn save_file_content(file_path: String, content: String) -> Result<(), String> {
    fs::write(&file_path, content)
        .map_err(|e| format!("保存文件失败: {}", e))
}

#[tauri::command]
fn search_in_files(dir_path: String, keyword: String) -> Result<SearchResult, String> {
    let mut matches = Vec::new();
    let mut total_files = 0;
    let path = PathBuf::from(&dir_path);

    if !path.exists() {
        return Err(format!("目录不存在: {}", dir_path));
    }

    if keyword.is_empty() {
        return Ok(SearchResult {
            matches,
            total_files: 0,
        });
    }

    let keyword_lower = keyword.to_lowercase();

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if file_path.is_file() {
            if let Some(ext) = file_path.extension() {
                if ext == "md" {
                    total_files += 1;
                    if let (Some(file_name), Some(path_str)) = (
                        file_path.file_name().and_then(|n| n.to_str()),
                        file_path.to_str(),
                    ) {
                        if let Ok(content) = fs::read_to_string(file_path) {
                            for (line_idx, line) in content.lines().enumerate() {
                                let line_lower = line.to_lowercase();
                                let mut find_start = 0;
                                while let Some(byte_pos) = line_lower[find_start..].find(&keyword_lower) {
                                    let actual_byte_pos = find_start + byte_pos;
                                    let char_start = line[..actual_byte_pos].chars().count();
                                    let char_end = char_start + keyword.chars().count();
                                    
                                    matches.push(SearchMatch {
                                        file_path: path_str.to_string(),
                                        file_name: file_name.to_string(),
                                        line_number: line_idx + 1,
                                        line_content: line.to_string(),
                                        match_start: char_start,
                                        match_end: char_end,
                                    });
                                    
                                    find_start = actual_byte_pos + keyword.len();
                                    if find_start >= line.len() {
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(SearchResult {
        matches,
        total_files,
    })
}

#[tauri::command]
fn get_all_tags(dir_path: String) -> Result<Vec<TagInfo>, String> {
    let path = PathBuf::from(&dir_path);

    if !path.exists() {
        return Err(format!("目录不存在: {}", dir_path));
    }

    let mut tag_counts: HashMap<String, usize> = HashMap::new();

    for entry in WalkDir::new(path)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let file_path = entry.path();
        if file_path.is_file() {
            if let Some(ext) = file_path.extension() {
                if ext == "md" {
                    let tags = extract_tags_from_file(&file_path.to_path_buf());
                    for tag in tags {
                        *tag_counts.entry(tag).or_insert(0) += 1;
                    }
                }
            }
        }
    }

    let mut tags: Vec<TagInfo> = tag_counts
        .into_iter()
        .map(|(name, count)| TagInfo { name, count })
        .collect();
    
    tags.sort_by(|a, b| {
        b.count.cmp(&a.count).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(tags)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            list_markdown_files,
            read_file_content,
            save_file_content,
            search_in_files,
            get_all_tags
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
