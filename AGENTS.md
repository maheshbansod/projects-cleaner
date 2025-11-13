# AGENTS.md

## Commands
- Build: `cargo build`
- Run: `cargo run -- [directory]`
- Test: `cargo test`
- Test single: `cargo test -- --exact test_name`
- Lint: `cargo clippy -- -D warnings`
- Format: `cargo fmt`
- Check: `cargo check`

## Code Style
- Use `anyhow::Result<T>` for error handling
- Imports: std → external → local modules, grouped logically
- Naming: `snake_case` for functions/variables, `PascalCase` for types/structs
- Use `derive(Debug, Clone)` for public structs
- Prefer `format!()` over string concatenation
- Use `Path::new()` and `to_string_lossy()` for path handling
- Error messages: use `eprintln!()` for errors, `println!()` for info
- TUI: ratatui with crossterm, vim-style navigation (j/k, Space, Esc)
- Project detection: Cargo.toml → Rust, package.json → Node.js