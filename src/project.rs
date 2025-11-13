use std::path::Path;
use std::fs;
use std::time::SystemTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProjectType {
    Rust,
    NodeJs,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub path: String,
    pub name: String,
    pub project_type: ProjectType,
    pub last_modified: SystemTime,
}

impl Project {
    pub fn new(path: &str) -> Self {
        let path_obj = Path::new(path);
        let name = path_obj
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        
        let project_type = Self::detect_project_type(path_obj);
        
        let last_modified = fs::metadata(path_obj)
            .and_then(|metadata| metadata.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        
        Self {
            path: path.to_string(),
            name,
            project_type,
            last_modified,
        }
    }
    
    fn detect_project_type(path: &Path) -> ProjectType {
        if path.join("Cargo.toml").exists() {
            ProjectType::Rust
        } else if path.join("package.json").exists() {
            ProjectType::NodeJs
        } else {
            ProjectType::Unknown
        }
    }
    
    pub fn is_valid_project(&self) -> bool {
        self.project_type != ProjectType::Unknown
    }
}