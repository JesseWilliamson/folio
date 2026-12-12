// Keep workspace preferences outside the vault, including for existing Obsidian vaults.
use super::*;
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
};
#[derive(serde::Deserialize, serde::Serialize)]
pub struct Session {
    pub tabs: Vec<String>,
    pub current: String,
    pub stars: HashSet<String>,
    pub collapsed: HashSet<String>,
    pub widths: Option<[f32; 2]>,
    pub left: bool,
    pub right: bool,
}
fn location(root: &Path) -> Option<PathBuf> {
    let mut id = DefaultHasher::new();
    root.hash(&mut id);
    Some(
        dirs::config_dir()?
            .join("folio")
            .join(format!("{:016x}.json", id.finish())),
    )
}
impl Session {
    pub fn load(vault: &Vault) -> Option<Self> {
        let mut session: Self =
            serde_json::from_slice(&fs::read(location(&vault.root)?).ok()?).ok()?;
        session.tabs.retain(|k| vault.notes.contains_key(k));
        session.stars.retain(|k| vault.notes.contains_key(k));
        Some(session)
    }
    pub fn save(s: &Folio) -> anyhow::Result<()> {
        let Some(file) = location(&s.vault.root) else {
            return Ok(());
        };
        let dir = file.parent().unwrap();
        fs::create_dir_all(dir)?;
        let tmp = tempfile::NamedTempFile::new_in(dir)?;
        serde_json::to_writer(
            tmp.as_file(),
            &Self {
                tabs: s.tabs.clone(),
                current: s.key.clone(),
                stars: s.stars.clone(),
                collapsed: s.collapsed.clone(),
                widths: Some(s.widths),
                left: s.left,
                right: s.right,
            },
        )?;
        tmp.persist(file)?;
        Ok(())
    }
}
