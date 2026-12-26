// SPDX-License-Identifier: MPL-2.0
//! Browser storage facade for the existing PAL save serializers.
use pal_asset::vfs;
use std::{io, path::Path};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name=senaSave)]
    fn save(path: &str, data: &[u8]) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name=senaDelete)]
    fn delete(path: &str) -> Result<(), JsValue>;
}

fn error(e: JsValue) -> io::Error {
    io::Error::other(format!("browser save: {e:?}"))
}

pub fn open(path: impl AsRef<Path>) -> io::Result<io::Cursor<Vec<u8>>> {
    vfs::read_all(path.as_ref())
        .map(io::Cursor::new)
        .map_err(|e| io::Error::other(e.to_string()))
}

pub fn read_to_string(path: &Path) -> io::Result<String> {
    String::from_utf8(open(path)?.into_inner()).map_err(io::Error::other)
}

pub fn create_dir_all(_: &Path) -> io::Result<()> {
    // Manager stores relative paths in a flat map.
    Ok(())
}

pub fn write(path: &Path, data: impl AsRef<[u8]>) -> io::Result<()> {
    save(&path.to_string_lossy(), data.as_ref()).map_err(error)
}

pub fn copy(src: &Path, dest: &Path) -> io::Result<u64> {
    let bytes = open(src)?.into_inner();
    write(dest, &bytes)?;
    Ok(bytes.len() as u64)
}

pub fn remove_file(path: &Path) -> io::Result<()> {
    delete(&path.to_string_lossy()).map_err(error)
}

pub fn write_lock(path: &Path, value: i32) -> io::Result<()> {
    let mut data = open(path)?.into_inner();
    if data.len() < 8 || data.starts_with(b"SENARSAV") {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "missing save lock",
        ));
    }
    data[..4].copy_from_slice(&value.to_le_bytes());
    write(path, data)
}
