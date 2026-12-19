//! Resolving installed mods.
use std::{io, path::Path};

use rayon::prelude::*;
use tracing::instrument;

use crate::{
    core::{
        LocalMod,
        local::{collect_mod_zips, manifest::read_manifest},
    },
    log::anonymize,
};

/// Scans installed mods.
#[instrument(skip_all, fields(mods_dir = %anonymize(mods_dir)))]
pub fn scan_mods(mods_dir: &Path) -> io::Result<Vec<LocalMod>> {
    resolve_mods(mods_dir)
}

/// Resolves locally installed mods.
fn resolve_mods(mods_dir: &Path) -> io::Result<Vec<LocalMod>> {
    let files = collect_mod_zips(mods_dir)?;
    let mods = files
        .into_par_iter()
        .filter_map(|file| {
            let manifest = read_manifest(file.path()).ok()?;
            Some(LocalMod::new(file.clone(), manifest.name, manifest.version))
        })
        .collect();
    Ok(mods)
}
