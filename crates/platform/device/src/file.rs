/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:08:50.090713
+ Revised: 	2026/12/24 17:23:31.245340
*/

//! A file beside the app's data.

use std::io::{Error, ErrorKind};
use std::path::PathBuf;

const FILE: &str = "device.json";

fn file() -> Result<PathBuf, Error> {
    let folder = selkar_paths::data_dir().map_err(|error| Error::other(error.to_string()))?;
    Ok(folder.join(FILE))
}

pub(crate) fn read() -> Option<String> {
    let text = file().and_then(std::fs::read_to_string);
    text.inspect_err(|error| {
        if error.kind() != ErrorKind::NotFound {
            tracing::warn!(target: crate::LOG, %error, "the choices of this device could not be read");
        }
    })
    .ok()
}

pub(crate) fn write(text: &str) -> Result<(), Error> {
    let file = file()?;
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(file, text)
}
