# Projects Cleaner

A fast, interactive CLI tool to clean up build assets and dependencies in your development projects. Built with Rust and featuring a terminal UI for easy navigation and selection.

## Features

- 🔍 **Automatic Project Detection** - Scans for Rust (`Cargo.toml`) and Node.js (`package.json`) projects
- 📊 **Interactive TUI** - Terminal-based interface with vim-style navigation
- 🗂️ **Smart Asset Detection** - Identifies common build directories:
  - Rust: `target/`, `dist/`, `build/`
  - Node.js: `node_modules/`, `dist/`, `build/`, `.next/`, `.nuxt/`
- 📏 **Size Analysis** - Shows disk usage for each asset directory
- 🔄 **Flexible Sorting** - Sort by last modified time or size (ascending/descending)
- ⚡ **Parallel Processing** - Fast scanning using Rayon
- ✅ **Selective Cleanup** - Choose which projects and assets to clean

## Installation

### From Source

```bash
git clone <repository-url>
cd projects-cleaner
cargo install
```


### Via Cargo install through git

```
cargo install --git https://github.com/maheshbansod/projects-cleaner.git
```

## Usage

### Basic Usage

Scan the current directory for projects:

```bash
projects-cleaner
```

Scan a specific directory:

```bash
projects-cleaner /path/to/projects
```

### Interactive Controls

The tool provides an interactive terminal interface with multiple modes:

#### Project Selection Mode
- `↑/k` - Move up
- `↓/j` - Move down  
- `Space/Enter` - Toggle project selection
- `c` - Confirm cleanup (when projects are selected)
- `s` - Open sort menu
- `q` - Quit

#### Sort Menu
- `↑/k ↓/j` - Navigate sort options
- `Enter` - Select sort option
- `Esc` - Back to project list

#### Confirmation Mode
- `y/Y` - Confirm and delete selected assets
- `n/N/Esc` - Cancel and go back
