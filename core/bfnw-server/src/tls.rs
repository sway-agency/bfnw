use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use rcgen::{CertifiedKey, generate_simple_self_signed};

use crate::error::ServerError;

const PRIVATE: u32 = 0o600;

pub struct TlsFiles {
    pub cert: PathBuf,
    pub key: PathBuf,
}

pub fn ensure(dir: &str, hosts: &[String]) -> Result<TlsFiles, ServerError> {
    let dir = Path::new(dir);
    let files = TlsFiles {
        cert: dir.join("cert.pem"),
        key: dir.join("key.pem"),
    };
    if files.cert.exists() && files.key.exists() {
        return Ok(files);
    }
    fs::create_dir_all(dir)?;
    let CertifiedKey { cert, signing_key } = generate_simple_self_signed(hosts.to_vec())
        .map_err(|error| ServerError::Config(format!("tls certificate: {error}")))?;
    fs::write(&files.key, signing_key.serialize_pem())?;
    fs::set_permissions(&files.key, fs::Permissions::from_mode(PRIVATE))?;
    fs::write(&files.cert, cert.pem())?;
    fs::write(dir.join("cert.der"), cert.der())?;
    Ok(files)
}

#[cfg(test)]
mod tests;
