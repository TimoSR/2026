use std::fs;
use std::io;
use std::path::Path;

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=src");

    let mut modules = Vec::new();
    find_configs(Path::new("src"), &mut modules)?;
    modules.sort();

    let source_dir = fs::canonicalize("src")?;
    let mut declarations = String::new();
    let mut roots = std::collections::BTreeSet::new();
    for module in &modules {
        let root = match module.split_once('/') {
            Some((name, _)) => name,
            None => module.as_str(),
        };
        roots.insert(root);
    }

    for root in roots {
        let mut path = source_dir.join(root).join("mod.rs");
        if !path.try_exists()? {
            path = source_dir.join(format!("{root}.rs"));
        }
        declarations.push_str(&format!("#[path = {path:?}] pub mod {root};\n"));
    }

    // Reference the application's shared settings so Rust checks visibility and types.
    let mut source = String::from("{\n");
    for module in modules {
        let rust_path = module.replace('/', "::");
        source.push_str(&format!(
            "    write_config(&directory.join(\"{module}.json\"), &crate::{rust_path}::CONFIG)?;\n"
        ));
    }
    source.push_str("}\n");

    let output =
        std::env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("Missing Cargo OUT_DIR"))?;
    let output = Path::new(&output);
    fs::write(output.join("modules.rs"), declarations)?;
    fs::write(output.join("configs.rs"), source)
}

fn find_configs(directory: &Path, modules: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let folder = entry.path();
        if folder.join("_config.rs").try_exists()? {
            let mut names = Vec::new();
            for component in folder.components().skip(1) {
                let name = component.as_os_str().to_string_lossy();
                if !name
                    .chars()
                    .all(|character| character.is_alphanumeric() || character == '_')
                {
                    return Err(io::Error::other(format!(
                        "Invalid module name in {}",
                        folder.display()
                    )));
                }
                names.push(name);
            }
            modules.push(names.join("/"));
        }
        find_configs(&folder, modules)?;
    }
    Ok(())
}
