use anyhow::Result;
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "killer")]
#[command(about = "KILLER system management CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 创建一个新的微服务
    NewService {
        /// 服务名称 (例如: order-service)
        name: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::NewService { name } => {
            scaffold_service(&name)?;
        }
    }

    Ok(())
}

fn scaffold_service(name: &str) -> Result<()> {
    let base_path = PathBuf::from("services").join(name);
    if base_path.exists() {
        anyhow::bail!("Service {} already exists", name);
    }

    println!("Scaffolding new service: {} at {:?}", name, base_path);

    // 1. 创建目录结构
    let dirs = ["src", "tests", "migrations", "proto"];
    for dir in dirs {
        fs::create_dir_all(base_path.join(dir))?;
    }

    // 2. 创建 Cargo.toml
    let cargo_toml = format!(
        r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2024"

[dependencies]
shared-auth = {{ path = "../../shared/auth" }}
api-contracts = {{ path = "../../shared/api-contracts" }}
observability = {{ path = "../../shared/observability" }}
tokio = {{ workspace = true }}
axum = {{ workspace = true }}
serde = {{ workspace = true }}
"#
    );
    fs::write(base_path.join("Cargo.toml"), cargo_toml)?;

    // 3. 创建 src/main.rs
    let main_rs = format!(
        r#"use observability;

#[tokio::main]
async fn main() -> anyhow::Result<()> {{
    observability::init("{name}")?;
    println!("Hello from {name}!");
    Ok(())
}}
"#
    );
    fs::write(base_path.join("src/main.rs"), main_rs)?;

    // 4. 更新根目录 Cargo.toml (可选，通常手动或通过脚本)
    println!(
        "Service scaffolded. Don't forget to add it to the root Cargo.toml workspace members."
    );

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_scaffold_structure() {
        let temp = tempdir().unwrap();
        std::env::set_current_dir(temp.path()).unwrap();

        fs::create_dir("services").unwrap();
        scaffold_service("test-svc").unwrap();

        assert!(temp.path().join("services/test-svc/Cargo.toml").exists());
        assert!(temp.path().join("services/test-svc/src/main.rs").exists());
        assert!(temp.path().join("services/test-svc/migrations").is_dir());
    }
}
