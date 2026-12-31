//! Where the tests put their files.

use std::path::{Path, PathBuf};

/// A folder for this build outside the repository. The check looks at every record in the repository, also in
/// `target/`, so a copy that a test leaves there makes it report a repeated entity.
pub fn temporary() -> PathBuf {
    let build = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let build = build.strip_prefix("/").unwrap_or(build);
    let folder = std::env::temp_dir()
        .join("business-process-tests")
        .join(build);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}
