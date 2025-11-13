use std::path::Path;
use walkdir::WalkDir;
use anyhow::Result;
use crate::project::{Project, ProjectType};

#[derive(Debug, Clone)]
pub struct Asset {
    pub name: String,
    pub path: String,
    pub size_bytes: u64,
    pub selected: bool,
}

#[derive(Debug)]
pub struct ProjectWithAssets {
    pub project: Project,
    pub assets: Vec<Asset>,
    pub total_size: u64,
}

impl ProjectWithAssets {
    pub fn new(project: Project) -> Result<Self> {
        let assets = Self::detect_assets(&project)?;
        let total_size = assets.iter().map(|a| a.size_bytes).sum();
        
        Ok(Self {
            project,
            assets,
            total_size,
        })
    }
    
    fn detect_assets(project: &Project) -> Result<Vec<Asset>> {
        let mut assets = Vec::new();
        let project_path = Path::new(&project.path);
        
        let asset_dirs = match project.project_type {
            ProjectType::Rust => vec!["target", "dist", "build"],
            ProjectType::NodeJs => vec!["node_modules", "dist", "build", ".next", ".nuxt"],
            ProjectType::Unknown => vec![],
        };
        
        for asset_dir in asset_dirs {
            let asset_path = project_path.join(asset_dir);
            if asset_path.exists() && asset_path.is_dir() {
                let size = Self::calculate_dir_size(&asset_path)?;
                assets.push(Asset {
                    name: asset_dir.to_string(),
                    path: asset_path.to_string_lossy().to_string(),
                    size_bytes: size,
                    selected: false,
                });
            }
        }
        
        Ok(assets)
    }
    
    fn calculate_dir_size(dir: &Path) -> Result<u64> {
        let mut total_size = 0u64;
        
        for entry in WalkDir::new(dir)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total_size += metadata.len();
                }
            }
        }
        
        Ok(total_size)
    }
    
    pub fn toggle_asset_selection(&mut self, asset_index: usize) {
        if let Some(asset) = self.assets.get_mut(asset_index) {
            asset.selected = !asset.selected;
        }
    }
    
    pub fn select_all_assets(&mut self) {
        for asset in &mut self.assets {
            asset.selected = true;
        }
    }
    
    pub fn deselect_all_assets(&mut self) {
        for asset in &mut self.assets {
            asset.selected = false;
        }
    }
    
    pub fn get_selected_size(&self) -> u64 {
        self.assets.iter()
            .filter(|a| a.selected)
            .map(|a| a.size_bytes)
            .sum()
    }
}

pub fn format_size(size_bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = size_bytes as f64;
    let mut unit_index = 0;
    
    while size >= 1024.0 && unit_index < UNITS.len() - 1 {
        size /= 1024.0;
        unit_index += 1;
    }
    
    if unit_index == 0 {
        format!("{} {}", size_bytes, UNITS[unit_index])
    } else {
        format!("{:.1} {}", size, UNITS[unit_index])
    }
}