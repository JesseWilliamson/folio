use anyhow::{Context, Result, ensure};
use pulldown_cmark::{Event, Options, Parser, Tag};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

pub fn markdown(s: &str) -> Parser<'_> {
    Parser::new_ext(
        s,
        Options::ENABLE_WIKILINKS | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH,
    )
}
pub fn title(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}
pub fn links(body: &str) -> Vec<String> {
    markdown(body)
        .filter_map(|e| {
            if let Event::Start(Tag::Link { dest_url, .. }) = e {
                Some(dest_url.to_string())
            } else {
                None
            }
        })
        .collect()
}
pub struct Vault {
    pub root: PathBuf,
    pub notes: BTreeMap<String, String>,
    by_title: BTreeMap<String, Option<String>>,
    pub incoming: BTreeMap<String, std::collections::BTreeSet<String>>,
}
impl Vault {
    pub fn load(root: &Path) -> Result<Self> {
        let root = root.canonicalize()?;
        ensure!(root.is_dir(), "Choose a directory");
        let mut notes = BTreeMap::new();
        for entry in WalkDir::new(&root)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !e.file_name().to_string_lossy().starts_with('.'))
        {
            let e = entry?;
            if !e.file_type().is_file() || e.path().extension().is_none_or(|s| s != "md") {
                continue;
            }
            let key = e
                .path()
                .strip_prefix(&root)?
                .with_extension("")
                .to_str()
                .context("Non-UTF8 path")?
                .replace(std::path::MAIN_SEPARATOR, "/");
            notes.insert(
                key,
                fs::read_to_string(e.path())
                    .with_context(|| format!("Cannot read {}", e.path().display()))?,
            );
        }
        let mut v = Self {
            root,
            notes,
            incoming: BTreeMap::new(),
            by_title: BTreeMap::new(),
        };
        v.rebuild();
        Ok(v)
    }
    fn index(&mut self, key: &str) {
        for link in links(&self.notes[key]) {
            if let Some(target) = self.resolve(key, &link) {
                self.incoming
                    .entry(target)
                    .or_default()
                    .insert(key.to_owned());
            }
        }
    }
    fn rebuild(&mut self) {
        self.incoming.clear();
        self.by_title.clear();
        for k in self.notes.keys() {
            self.by_title
                .entry(title(k).to_lowercase())
                .and_modify(|entry| *entry = None)
                .or_insert_with(|| Some(k.clone()));
        }
        for k in self.notes.keys().cloned().collect::<Vec<_>>() {
            self.index(&k)
        }
    }
    pub fn resolve(&self, from: &str, link: &str) -> Option<String> {
        let target = link.split('#').next()?.trim();
        let target = target.strip_suffix(".md").unwrap_or(target);
        if target.is_empty() {
            return Some(from.to_owned());
        }
        if let Some((folder, _)) = from.rsplit_once('/') {
            let key = format!("{folder}/{target}");
            if self.notes.contains_key(&key) {
                return Some(key);
            }
        }
        if self.notes.contains_key(target) {
            return Some(target.to_owned());
        }
        self.by_title.get(&target.to_lowercase())?.clone()
    }
    pub fn ambiguous(&self, link: &str) -> bool {
        let target = link.split('#').next().unwrap_or_default().trim();
        let target = target.strip_suffix(".md").unwrap_or(target);
        matches!(self.by_title.get(&target.to_lowercase()), Some(None))
    }
    pub fn create(&mut self, name: &str) -> Result<String> {
        let name = name.trim();
        let name = name.strip_suffix(".md").unwrap_or(name);
        ensure!(
            !name.contains(['\\', ':', '\n', '\r'])
                && name
                    .split('/')
                    .all(|s| !s.trim().is_empty() && !s.starts_with('.')),
            "Enter a note name or Folder/Name"
        );
        let mut path = self.root.clone();
        let mut parts = name.split('/').peekable();
        while let Some(p) = parts.next() {
            if parts.peek().is_none() {
                path.push(format!("{p}.md"));
                break;
            }
            path.push(p);
            if !path.try_exists()? {
                fs::create_dir(&path)?
            }
            ensure!(fs::symlink_metadata(&path)?.is_dir(), "Unsafe folder");
        }
        fs::File::create_new(path)?;
        self.notes.insert(name.into(), String::new());
        self.rebuild();
        Ok(name.to_owned())
    }
    pub fn save(&mut self, key: &str, body: String) -> Result<()> {
        let old = self.notes.get_mut(key).context("Unknown note")?;
        if body == *old {
            return Ok(());
        }
        let path = self.root.join(format!("{key}.md"));
        ensure!(path.canonicalize()? == path, "Path changed");
        let meta = fs::metadata(&path)?;
        ensure!(!meta.permissions().readonly(), "Read-only file");
        let mut tmp = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
        tmp.write_all(body.as_bytes())?;
        tmp.as_file().set_permissions(meta.permissions())?;
        tmp.as_file().sync_all()?;
        ensure!(
            fs::read_to_string(&path)? == *old,
            "External edit detected. Copy your draft before reloading."
        );
        tmp.persist(path)?;
        *old = body;
        for refs in self.incoming.values_mut() {
            refs.remove(key);
        }
        self.index(key);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (tempfile::TempDir, Vault) {
        let d = tempfile::tempdir().unwrap();
        let v = Vault::load(d.path()).unwrap();
        (d, v)
    }
    #[test]
    fn round_trip() -> Result<()> {
        let (d, mut v) = fixture();
        let k = v.create("Journal/Đà Nẵng.md")?;
        v.save(&k, "Hi 🦀".into())?;
        assert_eq!(Vault::load(d.path())?.notes[&k], "Hi 🦀");
        assert!(v.create(&k).is_err());
        Ok(())
    }
    #[test]
    fn conflict() -> Result<()> {
        let (d, mut v) = fixture();
        v.create("A")?;
        fs::write(d.path().join("A.md"), "outside")?;
        assert!(v.save("A", "mine".into()).is_err());
        assert_eq!(Vault::load(d.path())?.notes["A"], "outside");
        Ok(())
    }
    #[test]
    fn traversal() {
        let (_d, mut v) = fixture();
        for n in [
            "../a",
            "/a",
            ".obsidian/config",
            "a/../b",
            "a//b",
            "C:\\x",
            "",
        ] {
            assert!(v.create(n).is_err())
        }
    }
    #[test]
    fn aliases() {
        assert_eq!(
            links("[[Sea|Water]] and [[Day#Sun]] `[[code]]`"),
            ["Sea", "Day#Sun"]
        )
    }
    #[test]
    fn ambiguity() -> Result<()> {
        let (_d, mut v) = fixture();
        v.create("One/A")?;
        v.create("Two/A")?;
        assert_eq!(v.resolve("One/B", "A").as_deref(), Some("One/A"));
        assert_eq!(v.resolve("B", "A"), None);
        assert!(v.ambiguous("a.md#section"));
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn symlinks() -> Result<()> {
        let (d, mut v) = fixture();
        let outside = tempfile::tempdir()?;
        std::os::unix::fs::symlink(outside.path(), d.path().join("alias"))?;
        assert!(v.create("alias/X").is_err());
        assert!(!outside.path().join("X.md").exists());
        Ok(())
    }
}

#[test]
fn refresh_backlinks() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let mut v = Vault::load(dir.path())?;
    v.create("A")?;
    v.save("A", "[[B]]".into())?;
    v.create("Folder/B")?;
    assert!(v.incoming["Folder/B"].contains("A"));
    v.save("A", "no links".into())?;
    assert!(v.incoming["Folder/B"].is_empty());
    Ok(())
}
