use std::fs;
use anyhow::Result;

pub fn cleanup_assets(assets_to_remove: &[(String, Vec<String>)]) -> Result<()> {
    for (project_path, assets) in assets_to_remove {
        println!("Cleaning up project: {}", project_path);
        
        for asset_path in assets {
            match fs::remove_dir_all(asset_path) {
                Ok(_) => println!("  ✓ Removed: {}", asset_path),
                Err(e) => eprintln!("  ✗ Failed to remove {}: {}", asset_path, e),
            }
        }
    }
    
    Ok(())
}