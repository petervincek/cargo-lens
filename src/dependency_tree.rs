use std::{collections::HashMap, fs};

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct LockFile {
    pub package: Vec<Package>,
}

#[derive(Debug, Deserialize)]
pub struct Package {
    pub name: String,
    pub version: String,
    pub dependencies: Option<Vec<String>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DependencyNode {
    pub name: String,
    pub version: String,
    pub children: Vec<DependencyNode>,
}

pub fn parse_lockfile(path: &str) -> anyhow::Result<LockFile> {
    let content = fs::read_to_string(path)?;
    parse_lockfile_content(&content)
}

fn parse_lockfile_content(content: &str) -> anyhow::Result<LockFile> {
    let lockfile: LockFile = toml::from_str(&content)?;
    Ok(lockfile)
}

pub fn build_dependency_tree(lockfile: &LockFile, root_name: &str) -> Option<DependencyNode> {
    // create a map data sctructure for a quick lookup of packages
    // where the key is a tuple of (package name, package version)
    let mut package_map = HashMap::new();
    for pkg in &lockfile.package {
        package_map.insert((pkg.name.clone(), pkg.version.clone()), pkg);
    }

    // find the root package in the lockfile
    let root_pkg = lockfile.package.iter().find(|pkg| pkg.name == root_name)?;
    Some(build_node(root_pkg, &package_map))
}

fn build_node<'a>(
    pkg: &'a Package,
    cache_map: &HashMap<(String, String), &'a Package>,
) -> DependencyNode {
    let mut children = Vec::new();
    if let Some(deps) = &pkg.dependencies {
        for dep_name in deps {
            if let Some((_, dep_pkg)) = cache_map
                .iter()
                .find(|((name, _version), _package)| name == dep_name)
            {
                children.push(build_node(dep_pkg, cache_map));
            }
        }
    }
    DependencyNode {
        name: pkg.name.clone(),
        version: pkg.version.clone(),
        children,
    }
}

pub fn dependency_tree_to_lines(node: &DependencyNode, indent: usize) -> Vec<String> {
    let indent_prefix = "  ".repeat(indent);
    let mut acc = Vec::new();
    acc.push(format!("{}{} v{}", indent_prefix, node.name, node.version));
    for child in &node.children {
        let lines = dependency_tree_to_lines(child, indent + 1);
        acc.extend(lines);
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_LOCK: &str = r#"
        [[package]]
        name = "ratatui"
        version = "0.25.0"
        dependencies = [
            "crossterm",
            "serde",
        ]

        [[package]]
        name = "crossterm"
        version = "0.27.0"

        [[package]]
        name = "serde"
        version = "1.0.0"
    "#;

    #[test]
    fn test_parse_lockfile_from_str() {
        let lockfile: LockFile = parse_lockfile_content(SAMPLE_LOCK).expect("Should parse TOML");
        assert_eq!(lockfile.package.len(), 3);

        let ratatui = &lockfile.package[0];
        assert_eq!(ratatui.name, "ratatui");
        assert_eq!(ratatui.version, "0.25.0");
        let deps = ratatui.dependencies.as_ref().unwrap();
        assert!(deps.contains(&"crossterm".to_string()));
        assert!(deps.contains(&"serde".to_string()));

        let crossterm = &lockfile.package[1];
        assert_eq!(crossterm.name, "crossterm");
        assert_eq!(crossterm.version, "0.27.0");
        assert!(crossterm.dependencies.is_none());

        let serde = &lockfile.package[2];
        assert_eq!(serde.name, "serde");
        assert_eq!(serde.version, "1.0.0");
        assert!(serde.dependencies.is_none());
    }

    #[test]
    fn test_parse_lockfile_missing_dependencies() {
        let lockfile: LockFile = parse_lockfile_content(
            r#"
            [[package]]
            name = "foo"
            version = "1.2.3"
        "#,
        )
        .expect("Should parse TOML");
        assert_eq!(lockfile.package.len(), 1);
        let foo = &lockfile.package[0];
        assert_eq!(foo.name, "foo");
        assert_eq!(foo.version, "1.2.3");
        assert!(foo.dependencies.is_none());
    }

    #[test]
    fn test_build_dependency_tree_simple() {
        let lockfile: LockFile = parse_lockfile_content(SAMPLE_LOCK).expect("Should parse TOML");
        let tree = build_dependency_tree(&lockfile, "ratatui").expect("Should build tree");
        let expected = DependencyNode {
            name: "ratatui".to_string(),
            version: "0.25.0".to_string(),
            children: vec![
                DependencyNode {
                    name: "crossterm".to_string(),
                    version: "0.27.0".to_string(),
                    children: vec![],
                },
                DependencyNode {
                    name: "serde".to_string(),
                    version: "1.0.0".to_string(),
                    children: vec![],
                },
            ],
        };
        assert_eq!(tree, expected);
    }

    #[test]
    fn test_build_dependency_tree_missing_root() {
        let lockfile: LockFile = parse_lockfile_content(SAMPLE_LOCK).expect("Should parse TOML");
        let tree = build_dependency_tree(&lockfile, "notfound");
        assert!(tree.is_none());
    }

    #[test]
    fn test_build_dependency_tree_single_node() {
        let lockfile: LockFile = parse_lockfile_content(
            r#"
            [[package]]
            name = "foo"
            version = "1.2.3"
        "#,
        )
        .expect("Should parse TOML");
        let tree = build_dependency_tree(&lockfile, "foo").expect("Should build tree");
        let expected = DependencyNode {
            name: "foo".to_string(),
            version: "1.2.3".to_string(),
            children: vec![],
        };
        assert_eq!(tree, expected);
    }

    #[test]
    fn test_dependency_tree_to_lines_simple() {
        let node = DependencyNode {
            name: "root".to_string(),
            version: "1.0.0".to_string(),
            children: vec![
                DependencyNode {
                    name: "child1".to_string(),
                    version: "0.1.0".to_string(),
                    children: vec![],
                },
                DependencyNode {
                    name: "child2".to_string(),
                    version: "0.2.0".to_string(),
                    children: vec![],
                },
            ],
        };
        let lines = dependency_tree_to_lines(&node, 0);
        let expected = vec!["root v1.0.0", "  child1 v0.1.0", "  child2 v0.2.0"];
        assert_eq!(lines, expected);
    }

    #[test]
    fn test_dependency_tree_to_lines_nested() {
        let node = DependencyNode {
            name: "root".to_string(),
            version: "1.0.0".to_string(),
            children: vec![
                DependencyNode {
                    name: "child1".to_string(),
                    version: "0.1.0".to_string(),
                    children: vec![DependencyNode {
                        name: "grandchild".to_string(),
                        version: "0.0.1".to_string(),
                        children: vec![],
                    }],
                },
                DependencyNode {
                    name: "child2".to_string(),
                    version: "0.2.0".to_string(),
                    children: vec![],
                },
            ],
        };
        let lines = dependency_tree_to_lines(&node, 0);
        let expected = vec![
            "root v1.0.0",
            "  child1 v0.1.0",
            "    grandchild v0.0.1",
            "  child2 v0.2.0",
        ];
        assert_eq!(lines, expected);
    }

    #[test]
    fn test_dependency_tree_to_lines_single_node() {
        let node = DependencyNode {
            name: "only".to_string(),
            version: "9.9.9".to_string(),
            children: vec![],
        };
        let lines = dependency_tree_to_lines(&node, 0);
        let expected = vec!["only v9.9.9"];
        assert_eq!(lines, expected);
    }
}
