use super::runtime::error::FilterChainError;
use librashader::presets::{ParsePresetError, ShaderFeatures, ShaderPreset};
use librashader_pack::ShaderPresetPack;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

macro_rules! resource {
    ($resource:literal) => {
        include_bytes!($resource) as &[u8]
    };
}

use std::error::Error;
use std::fmt;

#[derive(Debug)]
pub enum LoadError {
    ParseError(ParsePresetError),
    IoError(std::io::Error),
    Pack(FilterChainError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LoadError::ParseError(details) => {
                write!(f, "Parse failed: {details}")
            }
            LoadError::IoError(details) => {
                write!(f, "File failed: {details}")
            }
            LoadError::Pack(details) => {
                write!(f, "Load failed: {details}")
            }
        }
    }
}

impl Error for LoadError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            LoadError::IoError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for LoadError {
    fn from(err: std::io::Error) -> Self {
        LoadError::IoError(err)
    }
}

impl From<ParsePresetError> for LoadError {
    fn from(err: ParsePresetError) -> Self {
        LoadError::ParseError(err)
    }
}

type File = (&'static str, &'static [u8]);

const NEWPIXIECRT: &[File] = &[
    ("glow.slang", resource!("./newpixiecrt/glow.slang")),
    (
        "blur_horiz.slang",
        resource!("./newpixiecrt/blur_horiz.slang"),
    ),
    (
        "blur_vert.slang",
        resource!("./newpixiecrt/blur_vert.slang"),
    ),
    (
        "newpixie-crt.slang",
        resource!("./newpixiecrt/newpixie-crt.slang"),
    ),
    (
        "newpixie-crt.slangp",
        resource!("./newpixiecrt/newpixie-crt.slangp"),
    ),
];

const FUBAXVR: &[File] = &[
    ("Chromatic.slang", resource!("./fubax_vr/Chromatic.slang")),
    (
        "FilmicSharpen.slang",
        resource!("./fubax_vr/FilmicSharpen.slang"),
    ),
    ("fubax_vr.slangp", resource!("./fubax_vr/fubax_vr.slangp")),
    (
        "fubax_vr_params.inc",
        resource!("./fubax_vr/fubax_vr_params.inc"),
    ),
    (
        "fubax_vr_shared_funcs.inc",
        resource!("./fubax_vr/fubax_vr_shared_funcs.inc"),
    ),
    ("nose.png", resource!("./fubax_vr/nose.png")),
    ("stock.slang", resource!("./fubax_vr/stock.slang")),
    ("VR.slang", resource!("./fubax_vr/VR.slang")),
    ("VR_nose.slang", resource!("./fubax_vr/VR_nose.slang")),
];

/// Whether a filter name from the config is the built-in curved CRT.
pub fn is_crt(filter: &str) -> bool {
    filter.eq_ignore_ascii_case("newpixiecrt")
}

/// Load the built-in filter with this name, or `None` if there is no such filter.
pub fn load(name: &str) -> Option<Result<ShaderPresetPack, LoadError>> {
    match name {
        "newpixiecrt" => Some(load_files(NEWPIXIECRT, "newpixie-crt.slangp")),
        "fubax_vr" => Some(load_files(FUBAXVR, "fubax_vr.slangp")),
        _ => None,
    }
}

/// The preset parser only reads from disk, so the files are written to a
/// private directory that is removed once everything is in memory.
fn load_files(files: &[File], preset: &str) -> Result<ShaderPresetPack, LoadError> {
    let dir = ScratchDir::new()?;
    for (name, content) in files {
        fs::write(dir.path().join(name), content)?;
    }
    let preset = ShaderPreset::try_parse(dir.path().join(preset), ShaderFeatures::NONE)?;
    ShaderPresetPack::load_from_preset(preset).map_err(LoadError::Pack)
}

/// A new directory in the system temp folder, deleted on drop.
pub(super) struct ScratchDir(PathBuf);

impl ScratchDir {
    pub(super) fn new() -> std::io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);

        let mut attempts = 0;
        loop {
            let path = std::env::temp_dir().join(format!(
                "omni-terminal-filter-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            // Fails if the path exists, so nobody else can plant files in it
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path)),
                Err(err)
                    if err.kind() == std::io::ErrorKind::AlreadyExists
                        && attempts < 64 =>
                {
                    attempts += 1;
                }
                Err(err) => return Err(err),
            }
        }
    }

    pub(super) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        if let Err(err) = fs::remove_dir_all(&self.0) {
            tracing::debug!("Failed to remove {}: {err}", self.0.display());
        }
    }
}
