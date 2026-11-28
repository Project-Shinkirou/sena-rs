use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use crate::archive_dat::{parse_archive_dat_paths, parse_archive_dat_profile};
use crate::decrypt::decrypt_pal_dollar_file;
use crate::error::{AssetError, Result};
use crate::key::{make_pac_key, PacKey};
use crate::nls::Nls;
use crate::pac::PacArchive;
use crate::vfs;

#[derive(Clone, Debug)]
pub enum AssetSource {
    Loose { path: PathBuf },
    Pac { pac_path: PathBuf, key: PacKey },
}

#[derive(Clone, Debug)]
pub struct LoadedAsset {
    pub name: String,
    pub bytes: Vec<u8>,
    pub source: AssetSource,
}

#[derive(Debug)]
pub struct ResourceManager {
    root: PathBuf,
    nls: Nls,
    paths: Vec<String>,
    pacs: HashMap<PathBuf, PacArchive>,
    language_archive: Option<String>,
    last_path_wins: bool,
    probe_budget: Option<usize>,
}

impl ResourceManager {
    pub fn new(root: impl Into<PathBuf>, nls: Nls) -> Self {
        Self {
            root: root.into(),
            nls,
            paths: Vec::new(),
            pacs: HashMap::new(),
            language_archive: None,
            last_path_wins: false,
            probe_budget: None,
        }
    }

    /// Limit native recognition to files inside the selected root.
    pub fn for_probe(root: &Path, nls: Nls) -> Result<Self> {
        let root = root
            .canonicalize()
            .map_err(|error| AssetError::io(root, error))?;
        let mut manager = Self::new(root, nls);
        manager.probe_budget = Some(64 * 1024 * 1024);
        Ok(manager)
    }

    /// Read a root-relative file through the same budget used by recognition.
    pub fn read_probe_file(&mut self, name: &str) -> Result<Vec<u8>> {
        let path = self.root.join(name);
        let path = self.confined_file(path)?;
        self.read_loose(&path)
    }

    pub fn bootstrap(root: impl Into<PathBuf>, nls: Nls) -> Result<Self> {
        Self::bootstrap_with_language(root, nls, None)
    }

    /// [`Self::bootstrap`] plus a per-language archive list.
    ///
    /// The FHD releases ship `archive_cn.dat` / `archive_tc.dat` next to
    /// `archive.dat`. They name the localized archives that carry the
    /// translated screens (`system_cn`, `etc_cn`, `movie_cn`, `update_cn`), and
    /// those are meant to shadow the base archives. The language list is added
    /// before the base list for that reason, and a list that does not exist is
    /// not an error, so a single-language install behaves exactly like
    /// [`Self::bootstrap`].
    pub fn bootstrap_with_language(
        root: impl Into<PathBuf>,
        nls: Nls,
        language_archive: Option<&str>,
    ) -> Result<Self> {
        Self::bootstrap_with_path_order(root, nls, language_archive, false)
    }

    /// Newer PalSystemPathSet prepends each path to its native linked list.
    /// Keep that precedence explicit so older release policies stay intact.
    pub fn bootstrap_with_path_order(
        root: impl Into<PathBuf>,
        nls: Nls,
        language_archive: Option<&str>,
        last_path_wins: bool,
    ) -> Result<Self> {
        let mut manager = Self::new(root, nls);
        manager.language_archive = language_archive.map(str::to_owned);
        manager.last_path_wins = last_path_wins;
        manager.select_archive_profile(0)?;
        Ok(manager)
    }

    /// Game.exe set_system_path clears the previous paths before reloading
    /// ARCHIVE.DAT. Missing profiles fail with only the bootstrap path left.
    pub fn select_archive_profile(&mut self, profile: usize) -> Result<()> {
        self.paths.clear();
        self.pacs.clear();
        self.add_path("data");
        let archive = match self.open("archive.dat") {
            Ok(asset) => asset,
            Err(AssetError::AssetNotFound { .. }) => {
                let key = make_pac_key("archive.dat", self.nls)?;
                self.try_open_in_base("csv", "archive.dat", &key)?
                    .ok_or_else(|| AssetError::AssetNotFound { name: "archive.dat".into() })?
            }
            Err(err) => return Err(err),
        };
        let paths = parse_archive_dat_profile(&archive.bytes, self.nls, profile)?;
        if self.probe_budget.is_some() && paths.len() > 64 {
            return Err(AssetError::InvalidArchiveDat {
                reason: "too many paths for startup recognition".into(),
            });
        }
        if let Some(list) = self.language_archive.clone().filter(|_| !self.last_path_wins) {
            self.add_archive_paths(&list)?;
        }
        for path in paths {
            self.add_path(path);
        }
        if let Some(list) = self.language_archive.clone().filter(|_| self.last_path_wins) {
            self.add_archive_paths(&list)?;
        }
        Ok(())
    }

    pub fn last_path_wins(&self) -> bool {
        self.last_path_wins
    }

    pub fn set_last_path_wins(&mut self, enabled: bool) {
        self.last_path_wins = enabled;
    }

    /// Append every search path named by an `archive*.dat` list, which is a
    /// `|`-separated list of base names just like `archive.dat`. Returns
    /// `false` when the list itself is absent.
    pub fn add_archive_paths(&mut self, list_name: &str) -> Result<bool> {
        let list = match self.open(list_name) {
            Ok(list) => list,
            Err(AssetError::AssetNotFound { .. }) => return Ok(false),
            Err(err) => return Err(err),
        };
        for path in parse_archive_dat_paths(&list.bytes, self.nls)? {
            self.add_path(path);
        }
        Ok(true)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn nls(&self) -> Nls {
        self.nls
    }

    pub fn paths(&self) -> &[String] {
        &self.paths
    }

    pub fn add_path(&mut self, path: impl AsRef<str>) {
        let normalized = normalize_relative_path(path.as_ref());
        if normalized.is_empty() {
            return;
        }
        if self.last_path_wins {
            // A repeated native registration becomes the newest list node.
            self.paths.retain(|existing| existing != &normalized);
            self.paths.push(normalized);
        } else if !self.paths.iter().any(|existing| existing == &normalized) {
            self.paths.push(normalized);
        }
    }

    pub fn preload_pacs(&mut self) -> Result<()> {
        let paths = self.paths.clone();
        for path in paths {
            let pac_path = self.pac_path_for_base(&path);
            if vfs::is_file(&pac_path) {
                self.ensure_pac_loaded(&pac_path)?;
            }
        }
        Ok(())
    }

    pub fn open(&mut self, name: &str) -> Result<LoadedAsset> {
        let key = make_pac_key(name, self.nls)?;

        let mut paths = self.paths.clone();
        if self.last_path_wins {
            paths.reverse();
        }
        for base in paths {
            if let Some(asset) = self.try_open_in_base(&base, name, &key)? {
                return Ok(asset);
            }
        }

        if let Some(asset) = self.try_open_in_root(name, &key)? {
            return Ok(asset);
        }

        Err(AssetError::AssetNotFound {
            name: name.to_owned(),
        })
    }

    pub fn open_decrypting(&mut self, name: &str) -> Result<LoadedAsset> {
        let mut asset = self.open(name)?;
        // Loose files are already decrypted by the PAC unpacker; only PAC-sourced
        // data carries the raw (encrypted) payload and needs the dollar-file transform.
        if matches!(asset.source, AssetSource::Pac { .. }) {
            decrypt_pal_dollar_file(name, &mut asset.bytes)?;
        }
        Ok(asset)
    }

    pub fn list_loaded_pacs(&self) -> impl Iterator<Item = &PacArchive> {
        self.pacs.values()
    }

    fn confined_file(&self, path: PathBuf) -> Result<PathBuf> {
        if self.probe_budget.is_none() {
            return Ok(path);
        }
        let resolved = path
            .canonicalize()
            .map_err(|error| AssetError::io(&path, error))?;
        if !resolved.starts_with(&self.root) || !resolved.is_file() {
            return Err(AssetError::Vfs {
                path,
                reason: "startup recognition is confined to the game root".into(),
            });
        }
        Ok(resolved)
    }

    fn read_loose(&mut self, path: &Path) -> Result<Vec<u8>> {
        if let Some(budget) = &mut self.probe_budget {
            let len = vfs::file_len(path)?;
            take_probe_budget(path, budget, len)?;
            vfs::read_range(path, 0, len)
        } else {
            vfs::read_all(path)
        }
    }

    fn read_pac(&mut self, path: &Path, key: &PacKey) -> Result<Option<Vec<u8>>> {
        self.ensure_pac_loaded(path)?;
        let pac = &self.pacs[path];
        let Some(entry) = pac.find_entry(key)? else {
            return Ok(None);
        };
        if let Some(budget) = &mut self.probe_budget {
            take_probe_budget(path, budget, entry.data_size as usize)?;
        }
        Ok(Some(pac.read_entry(entry)?))
    }

    fn try_open_in_base(
        &mut self,
        base: &str,
        name: &str,
        key: &PacKey,
    ) -> Result<Option<LoadedAsset>> {
        let loose = self.loose_path_for_base(base, name);
        if vfs::is_file(&loose) {
            let loose = self.confined_file(loose)?;
            let bytes = self.read_loose(&loose)?;
            return Ok(Some(LoadedAsset {
                name: name.to_owned(),
                bytes,
                source: AssetSource::Loose { path: loose },
            }));
        }

        let pac_path = self.pac_path_for_base(base);
        if !vfs::is_file(&pac_path) {
            return Ok(None);
        }
        let pac_path = self.confined_file(pac_path)?;
        if let Some(bytes) = self.read_pac(&pac_path, key)? {
            return Ok(Some(LoadedAsset {
                name: name.to_owned(),
                bytes,
                source: AssetSource::Pac {
                    pac_path,
                    key: *key,
                },
            }));
        }
        Ok(None)
    }

    fn try_open_in_root(&mut self, name: &str, key: &PacKey) -> Result<Option<LoadedAsset>> {
        let loose = join_pal_path(&self.root, name);
        if vfs::is_file(&loose) {
            let loose = self.confined_file(loose)?;
            let bytes = self.read_loose(&loose)?;
            return Ok(Some(LoadedAsset {
                name: name.to_owned(),
                bytes,
                source: AssetSource::Loose { path: loose },
            }));
        }
        if self.probe_budget.is_some() {
            return Ok(None);
        }

        let pac_path = append_pac_extension(&self.root);
        if vfs::is_file(&pac_path) {
            if let Some(bytes) = self.read_pac(&pac_path, key)? {
                return Ok(Some(LoadedAsset {
                    name: name.to_owned(),
                    bytes,
                    source: AssetSource::Pac {
                        pac_path,
                        key: *key,
                    },
                }));
            }
        }
        Ok(None)
    }

    fn loose_path_for_base(&self, base: &str, name: &str) -> PathBuf {
        let base_path = join_pal_path(&self.root, base);
        join_pal_path(&base_path, name)
    }

    fn pac_path_for_base(&self, base: &str) -> PathBuf {
        append_pac_extension(&join_pal_path(&self.root, base))
    }

    fn ensure_pac_loaded(&mut self, pac_path: &Path) -> Result<()> {
        if !self.pacs.contains_key(pac_path) {
            let pac = PacArchive::from_file_with_probe_budget(pac_path, self.probe_budget.as_mut())?;
            self.pacs.insert(pac_path.to_path_buf(), pac);
        }
        Ok(())
    }
}

pub(crate) fn take_probe_budget(path: &Path, budget: &mut usize, bytes: usize) -> Result<()> {
    *budget = budget.checked_sub(bytes).ok_or_else(|| AssetError::Vfs {
        path: path.to_path_buf(),
        reason: "startup recognition read budget exhausted".into(),
    })?;
    Ok(())
}

fn normalize_relative_path(path: &str) -> String {
    path.trim_matches(|c| c == '\\' || c == '/')
        .replace('/', "\\")
}

fn join_pal_path(base: &Path, pal_path: &str) -> PathBuf {
    let mut out = base.to_path_buf();
    for part in pal_path.split(|c| c == '\\' || c == '/') {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." {
            out.pop();
            continue;
        }
        out.push(part);
    }
    out
}

fn append_pac_extension(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".pac");
    PathBuf::from(s)
}

#[allow(dead_code)]
fn has_parent_dir(path: &Path) -> bool {
    path.components()
        .any(|component| matches!(component, Component::ParentDir))
}
