use anyhow::{Context, Result, ensure};
use std::{
    env, fs,
    io::Write,
    path::{Component, Path, PathBuf},
    process::Command,
};
use tempfile::NamedTempFile;

pub fn home() -> Result<PathBuf> {
    ensure!(
        unsafe { libc::geteuid() } != 0,
        "Run as your desktop user without sudo."
    );
    Ok(PathBuf::from(env::var_os("HOME").context("Missing HOME")?).canonicalize()?)
}
pub fn checked(base: &Path, name: &Path) -> Result<PathBuf> {
    let mut path = base.to_owned();
    for part in name.components() {
        ensure!(
            matches!(part, Component::Normal(_)),
            "Unsafe path {}",
            name.display()
        );
        path.push(part);
        ensure!(!path.is_symlink(), "Unexpected link {}", path.display());
    }
    ensure!(
        path != base && (!path.try_exists()? || path.is_file()),
        "Expected file {}",
        path.display()
    );
    Ok(path)
}
pub fn write(path: &Path, data: &[u8]) -> Result<()> {
    let dir = path.parent().context("Missing parent")?;
    fs::create_dir_all(dir)?;
    let mut file = NamedTempFile::new_in(dir)?;
    file.write_all(data)?;
    file.persist(path)?;
    Ok(())
}
pub fn output(command: &mut Command) -> Result<Vec<u8>> {
    let result = command.output()?;
    ensure!(
        result.status.success(),
        "{:?} failed: {}",
        command.get_program(),
        String::from_utf8_lossy(&result.stderr)
    );
    Ok(result.stdout)
}
pub fn digest(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
