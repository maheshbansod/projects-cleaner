mod project;
mod assets;
mod tui;
mod cleanup;

use clap::Parser;
use std::path::Path;
use anyhow::Result;
use walkdir::WalkDir;
use project::Project;
use assets::ProjectWithAssets;
use tui::run_ui;
use cleanup::cleanup_assets;

#[derive(Parser)]
#[command(name = "projects-cleaner")]
#[command(about = "A CLI tool to clean up build assets in projects")]
struct Args {
    /// Directory to scan for projects
    #[arg(default_value = ".")]
    directory: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    
    println!("Scanning directory: {}", args.directory);
    
    let projects = scan_directory(&args.directory)?;
    
    if projects.is_empty() {
        println!("No valid projects found.");
        return Ok(());
    }
    
    let mut projects_with_assets = Vec::new();
    for project in projects {
        let project_name = project.name.clone();
        match ProjectWithAssets::new(project) {
            Ok(project_with_assets) => {
                if !project_with_assets.assets.is_empty() {
                    projects_with_assets.push(project_with_assets);
                }
            }
            Err(e) => {
                eprintln!("Error scanning project {}: {}", project_name, e);
            }
        }
    }
    
    // Sort projects by last modified (oldest first)
    projects_with_assets.sort_by(|a, b| a.project.last_modified.cmp(&b.project.last_modified));
    
    if projects_with_assets.is_empty() {
        println!("No build assets found in any projects.");
        return Ok(());
    }
    
    let assets_to_remove = run_ui(projects_with_assets)?;
    
    if !assets_to_remove.is_empty() {
        println!("\nCleaning up selected assets...");
        cleanup_assets(&assets_to_remove)?;
        println!("Cleanup completed!");
    } else {
        println!("No assets selected for cleanup.");
    }
    
    Ok(())
}

fn scan_directory(directory: &str) -> Result<Vec<Project>> {
    let mut projects = Vec::new();
    let dir_path = Path::new(directory);
    
    if !dir_path.exists() {
        return Err(anyhow::anyhow!("Directory does not exist: {}", directory));
    }
    
    if !dir_path.is_dir() {
        return Err(anyhow::anyhow!("Path is not a directory: {}", directory));
    }
    
    for entry in WalkDir::new(dir_path)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        
        if path == dir_path {
            continue;
        }
        
        if path.is_dir() {
            let project = Project::new(&path.to_string_lossy());
            if project.is_valid_project() {
                projects.push(project);
            }
        }
    }
    
    Ok(projects)
}
