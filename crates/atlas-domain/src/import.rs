//! Explicit read-only manifest loader. A manifest cannot ask Atlas to execute code.
use crate::{AtlasError, Node, Result, hash_bytes};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Component, Path, PathBuf},
};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestEntry {
    pub node: Node,
    pub source_document: String,
}
pub fn inspect(root: &Path, entry: ManifestEntry, tenant: &str) -> Result<Node> {
    entry.node.validate(tenant)?;
    if entry.source_document != entry.node.source.relative_path {
        return Err(AtlasError::Invalid("manifest reference"));
    }
    let candidate = Path::new(&entry.source_document);
    if candidate
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(AtlasError::Invalid("manifest path"));
    }
    let root = root.canonicalize().map_err(|_| AtlasError::NotFound)?;
    let mut p = PathBuf::from(&root);
    for c in candidate.components() {
        p.push(c);
        let m = fs::symlink_metadata(&p).map_err(|_| AtlasError::NotFound)?;
        if m.file_type().is_symlink() {
            return Err(AtlasError::Invalid("symlink"));
        }
    }
    let p = p.canonicalize().map_err(|_| AtlasError::NotFound)?;
    if !p.starts_with(root) {
        return Err(AtlasError::Invalid("manifest escape"));
    }
    let m = fs::metadata(&p).map_err(|_| AtlasError::NotFound)?;
    if !m.is_file() || m.len() > 1024 * 1024 {
        return Err(AtlasError::Limit);
    }
    let bytes = fs::read(&p).map_err(|_| AtlasError::NotFound)?;
    if hash_bytes(&bytes) != entry.node.source.sha256 {
        return Err(AtlasError::Conflict);
    }
    Ok(entry.node)
}
