//! Local profile storage (KF-006, KF-009).
//!
//! Profiles live as one JSON file each in a directory chosen by the app (on
//! Windows, under the user's application data folder). Writes are atomic
//! (write a temporary file, flush, rename) so a crash never leaves half a file.
//! A file that fails to parse is moved aside as `*.corrupt-<timestamp>` and
//! reported, never silently deleted.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::workspace::{Profile, ProfileError};

/// Storage errors.
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("I/O error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error(transparent)]
    Invalid(#[from] ProfileError),
    #[error("profile name {0:?} has no letters or digits to build a file name from")]
    UnusableName(String),
    #[error("a different profile ({existing:?}) already uses the file for {requested:?}")]
    NameCollision { requested: String, existing: String },
    #[error("profile {0:?} was not found")]
    NotFound(String),
    #[error("profile file was corrupt and was moved to {backup}: {reason}")]
    Corrupt { backup: PathBuf, reason: String },
}

fn io_err(path: &Path) -> impl FnOnce(std::io::Error) -> StoreError + '_ {
    move |source| StoreError::Io {
        path: path.to_path_buf(),
        source,
    }
}

/// Result of loading every profile in the store.
#[derive(Debug, Default)]
pub struct LoadAll {
    pub profiles: Vec<Profile>,
    /// Files that were corrupt and moved aside (backup path, reason).
    pub recovered: Vec<(PathBuf, String)>,
}

/// A directory of profile files.
#[derive(Debug, Clone)]
pub struct ProfileStore {
    dir: PathBuf,
}

impl ProfileStore {
    /// Opens (and creates if needed) the store directory.
    pub fn open(dir: impl Into<PathBuf>) -> Result<Self, StoreError> {
        let dir = dir.into();
        fs::create_dir_all(&dir).map_err(io_err(&dir))?;
        Ok(Self { dir })
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// File name for a profile name: lowercase ASCII letters/digits joined by `-`.
    /// This also guarantees a name can never escape the store directory.
    pub fn file_stem(name: &str) -> Result<String, StoreError> {
        let mut stem = String::new();
        let mut pending_dash = false;
        for c in name.chars() {
            if c.is_ascii_alphanumeric() {
                if pending_dash && !stem.is_empty() {
                    stem.push('-');
                }
                pending_dash = false;
                stem.push(c.to_ascii_lowercase());
            } else {
                pending_dash = true;
            }
        }
        if stem.is_empty() {
            Err(StoreError::UnusableName(name.to_owned()))
        } else {
            Ok(stem)
        }
    }

    fn path_for(&self, name: &str) -> Result<PathBuf, StoreError> {
        Ok(self.dir.join(format!("{}.json", Self::file_stem(name)?)))
    }

    /// Validates and saves a profile atomically, replacing a previous version of it.
    pub fn save(&self, profile: &Profile) -> Result<PathBuf, StoreError> {
        profile.validate()?;
        let path = self.path_for(&profile.name)?;
        if path.exists() {
            match self.read(&path) {
                Ok(existing) if existing.name != profile.name => {
                    return Err(StoreError::NameCollision {
                        requested: profile.name.clone(),
                        existing: existing.name,
                    });
                }
                Ok(_) => {}
                // Never overwrite a file we could not read: keep the user's data aside first.
                Err(StoreError::Invalid(_)) => {
                    quarantine(&path)?;
                }
                Err(e) => return Err(e),
            }
        }
        write_atomic(&path, profile.to_json().as_bytes())?;
        Ok(path)
    }

    /// Loads one profile by its exact name. A corrupt file is moved aside and reported.
    ///
    /// Different names can share a file stem (`"Work!"` and `"work"`), so the
    /// name stored in the file must match; otherwise the profile is not found.
    pub fn load(&self, name: &str) -> Result<Profile, StoreError> {
        let path = self.path_for(name)?;
        if !path.exists() {
            return Err(StoreError::NotFound(name.to_owned()));
        }
        match self.read(&path) {
            Ok(p) if p.name == name => Ok(p),
            Ok(_) => Err(StoreError::NotFound(name.to_owned())),
            Err(StoreError::Invalid(e)) => {
                let backup = quarantine(&path)?;
                Err(StoreError::Corrupt {
                    backup,
                    reason: e.to_string(),
                })
            }
            Err(e) => Err(e),
        }
    }

    /// Loads every `*.json` profile, quarantining corrupt ones. Sorted by name.
    pub fn load_all(&self) -> Result<LoadAll, StoreError> {
        let mut out = LoadAll::default();
        let entries = fs::read_dir(&self.dir).map_err(io_err(&self.dir))?;
        for entry in entries {
            let path = entry.map_err(io_err(&self.dir))?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            match self.read(&path) {
                Ok(p) => out.profiles.push(p),
                Err(StoreError::Invalid(e)) => {
                    let backup = quarantine(&path)?;
                    out.recovered.push((backup, e.to_string()));
                }
                Err(e) => return Err(e),
            }
        }
        out.profiles.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }

    /// Renames a profile. Fails if the new name is already taken.
    pub fn rename(&self, old: &str, new: &str) -> Result<Profile, StoreError> {
        let mut profile = self.load(old)?;
        let old_path = self.path_for(old)?;
        let new_path = self.path_for(new)?;
        if new_path != old_path && new_path.exists() {
            let existing = self.read(&new_path).map(|p| p.name).unwrap_or_default();
            return Err(StoreError::NameCollision {
                requested: new.to_owned(),
                existing,
            });
        }
        profile.name = new.to_owned();
        profile.validate()?;
        write_atomic(&new_path, profile.to_json().as_bytes())?;
        if new_path != old_path {
            fs::remove_file(&old_path).map_err(io_err(&old_path))?;
        }
        Ok(profile)
    }

    /// Deletes a profile. The UI must ask the user to confirm first (KF-006).
    pub fn delete(&self, name: &str) -> Result<(), StoreError> {
        // `load` checks the stored name, so another profile that shares the
        // file stem is never deleted by mistake.
        self.load(name)?;
        let path = self.path_for(name)?;
        fs::remove_file(&path).map_err(io_err(&path))
    }

    fn read(&self, path: &Path) -> Result<Profile, StoreError> {
        let text = match crate::read_text_limited(path, crate::MAX_JSON_BYTES) {
            Ok(text) => text,
            // Too large or not UTF-8: treat as a corrupt profile so it gets quarantined.
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                return Err(StoreError::Invalid(ProfileError::Parse(e.to_string())));
            }
            Err(e) => return Err(io_err(path)(e)),
        };
        Ok(Profile::from_json(&text)?)
    }
}

/// Writes `bytes` to `path` via a temporary file in the same directory and a rename.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("profile");
    let tmp = dir.join(format!(".{file_name}.tmp-{}", std::process::id()));
    let result = (|| {
        let mut f = fs::File::create(&tmp).map_err(io_err(&tmp))?;
        f.write_all(bytes).map_err(io_err(&tmp))?;
        f.sync_all().map_err(io_err(&tmp))?;
        drop(f);
        // On Windows and Unix, std::fs::rename replaces an existing destination.
        fs::rename(&tmp, path).map_err(io_err(path))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

/// Moves a damaged file aside as `<name>.corrupt-<millis>` and returns the new path.
/// Reuse it for any other user file (settings, grants) that fails to parse.
pub fn quarantine(path: &Path) -> Result<PathBuf, StoreError> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let mut backup = path.as_os_str().to_owned();
    backup.push(format!(".corrupt-{stamp}"));
    let backup = PathBuf::from(backup);
    fs::rename(path, &backup).map_err(io_err(path))?;
    Ok(backup)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty directory under the system temp dir, removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> Self {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let dir = std::env::temp_dir().join(format!(
                "karasuflow-test-{tag}-{}-{stamp}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn file_stem_is_safe_and_readable() {
        assert_eq!(
            ProfileStore::file_stem("Work Mode").expect("stem"),
            "work-mode"
        );
        assert_eq!(
            ProfileStore::file_stem("../../etc/passwd").expect("stem"),
            "etc-passwd"
        );
        assert_eq!(
            ProfileStore::file_stem("C:\\Windows").expect("stem"),
            "c-windows"
        );
        assert!(ProfileStore::file_stem("💤").is_err());
    }

    #[test]
    fn save_load_persists_across_store_instances() {
        let tmp = TempDir::new("persist");
        let profile = Profile::new("Estudos").expect("profile");
        ProfileStore::open(&tmp.0)
            .expect("open")
            .save(&profile)
            .expect("save");
        let reopened = ProfileStore::open(&tmp.0).expect("reopen");
        assert_eq!(reopened.load("Estudos").expect("load"), profile);
    }

    #[test]
    fn corrupt_file_is_quarantined_not_deleted() {
        let tmp = TempDir::new("corrupt");
        let store = ProfileStore::open(&tmp.0).expect("open");
        fs::write(tmp.0.join("broken.json"), "{ not json").expect("write");
        store
            .save(&Profile::new("Good").expect("profile"))
            .expect("save");

        let all = store.load_all().expect("load all");
        assert_eq!(all.profiles.len(), 1);
        assert_eq!(all.recovered.len(), 1);
        assert!(
            all.recovered[0].0.exists(),
            "backup must keep the user's data"
        );
        assert!(!tmp.0.join("broken.json").exists());
    }

    #[test]
    fn rename_moves_file_and_refuses_collisions() {
        let tmp = TempDir::new("rename");
        let store = ProfileStore::open(&tmp.0).expect("open");
        store.save(&Profile::new("Old").expect("p")).expect("save");
        store
            .save(&Profile::new("Taken").expect("p"))
            .expect("save");

        assert!(matches!(
            store.rename("Old", "taken"),
            Err(StoreError::NameCollision { .. })
        ));
        store.rename("Old", "New name").expect("rename");
        assert!(matches!(store.load("Old"), Err(StoreError::NotFound(_))));
        assert_eq!(store.load("New name").expect("load").name, "New name");
    }

    #[test]
    fn names_that_share_a_file_stem_do_not_overwrite_each_other() {
        let tmp = TempDir::new("collide");
        let store = ProfileStore::open(&tmp.0).expect("open");
        store
            .save(&Profile::new("Work!").expect("p"))
            .expect("save");
        assert!(matches!(
            store.save(&Profile::new("Work?").expect("p")),
            Err(StoreError::NameCollision { .. })
        ));
    }

    #[test]
    fn names_that_share_a_file_stem_do_not_load_or_delete_each_other() {
        let tmp = TempDir::new("stem-lookup");
        let store = ProfileStore::open(&tmp.0).expect("open");
        store
            .save(&Profile::new("Work!").expect("p"))
            .expect("save");
        assert!(matches!(store.load("work"), Err(StoreError::NotFound(_))));
        assert!(matches!(store.delete("WORK"), Err(StoreError::NotFound(_))));
        assert!(matches!(
            store.rename("work", "Other"),
            Err(StoreError::NotFound(_))
        ));
        assert_eq!(store.load("Work!").expect("still there").name, "Work!");
    }

    #[test]
    fn saving_over_a_corrupt_file_quarantines_it_first() {
        let tmp = TempDir::new("save-corrupt");
        let store = ProfileStore::open(&tmp.0).expect("open");
        fs::write(tmp.0.join("work.json"), "{ broken").expect("write");
        store.save(&Profile::new("Work").expect("p")).expect("save");
        let backups: Vec<_> = fs::read_dir(&tmp.0)
            .expect("dir")
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().contains(".corrupt-"))
            .collect();
        assert_eq!(backups.len(), 1, "the broken original must be kept");
        assert_eq!(
            fs::read_to_string(backups[0].path()).expect("read"),
            "{ broken"
        );
        assert_eq!(store.load("Work").expect("load").name, "Work");
    }

    #[test]
    fn oversized_profile_file_is_quarantined_without_loading_it() {
        let tmp = TempDir::new("huge");
        let store = ProfileStore::open(&tmp.0).expect("open");
        let huge = vec![b' '; (crate::MAX_JSON_BYTES + 10) as usize];
        fs::write(tmp.0.join("huge.json"), huge).expect("write");
        assert!(matches!(
            store.load("huge"),
            Err(StoreError::Corrupt { .. })
        ));
    }

    #[test]
    fn a_file_that_is_not_utf8_is_quarantined_not_fatal() {
        let tmp = TempDir::new("utf8");
        let store = ProfileStore::open(&tmp.0).expect("open");
        store.save(&Profile::new("Good").expect("p")).expect("save");
        fs::write(tmp.0.join("binary.json"), [0xff, 0xfe, 0x00]).expect("write");
        let all = store
            .load_all()
            .expect("one bad file must not block the rest");
        assert_eq!(all.profiles.len(), 1);
        assert_eq!(all.recovered.len(), 1);
    }

    #[test]
    fn delete_removes_profile() {
        let tmp = TempDir::new("delete");
        let store = ProfileStore::open(&tmp.0).expect("open");
        store.save(&Profile::new("Temp").expect("p")).expect("save");
        store.delete("Temp").expect("delete");
        assert!(matches!(store.delete("Temp"), Err(StoreError::NotFound(_))));
    }

    #[test]
    fn atomic_write_leaves_no_temp_files() {
        let tmp = TempDir::new("atomic");
        let target = tmp.0.join("a.json");
        write_atomic(&target, b"one").expect("write 1");
        write_atomic(&target, b"two").expect("write 2");
        assert_eq!(fs::read_to_string(&target).expect("read"), "two");
        let leftovers = fs::read_dir(&tmp.0).expect("dir").count();
        assert_eq!(leftovers, 1);
    }
}
