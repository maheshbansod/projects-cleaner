mod assets;
mod cleanup;
mod project;
mod tui;

use anyhow::Result;
use assets::ProjectWithAssets;
use clap::Parser;
use cleanup::cleanup_assets;
use project::Project;
use rayon::prelude::*;
use std::path::Path;
use tui::run_ui;
use walkdir::WalkDir;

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

    let projects_with_assets: Vec<ProjectWithAssets> = projects
        .into_par_iter()
        .filter_map(|project| {
            let project_name = project.name.clone();
            match ProjectWithAssets::new(project) {
                Ok(project_with_assets) => {
                    if !project_with_assets.assets.is_empty() {
                        Some(project_with_assets)
                    } else {
                        None
                    }
                }
                Err(e) => {
                    eprintln!("Error scanning project {}: {}", project_name, e);
                    None
                }
            }
        })
        .collect();

    // Initial sorting will be handled by the App struct
    // projects_with_assets.sort_by(|a, b| a.project.last_modified.cmp(&b.project.last_modified));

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
    let dir_path = Path::new(directory);

    if !dir_path.exists() {
        return Err(anyhow::anyhow!("Directory does not exist: {}", directory));
    }

    if !dir_path.is_dir() {
        return Err(anyhow::anyhow!("Path is not a directory: {}", directory));
    }

    let projects: Vec<Project> = WalkDir::new(dir_path)
        .max_depth(1)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|entry| entry.path() != dir_path && entry.path().is_dir())
        .collect::<Vec<_>>()
        .par_iter()
        .map(|entry| Project::new(&entry.path().to_string_lossy()))
        .filter(|project| project.is_valid_project())
        .collect();

    Ok(projects)
}
