use anyhow::Result;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct VaultEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
    pub expanded: bool,
}

pub struct Vault {
    pub root: PathBuf,
    pub entries: Vec<VaultEntry>,
    pub selected: usize,
}

impl Vault {
    pub fn open(root: PathBuf) -> Result<Self> {
        let mut vault = Self {
            root,
            entries: Vec::new(),
            selected: 0,
        };
        vault.refresh()?;
        Ok(vault)
    }

    pub fn refresh(&mut self) -> Result<()> {
        self.entries.clear();
        for entry in WalkDir::new(&self.root)
            .min_depth(1)
            .max_depth(10)
            .sort_by_file_name()
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let depth = entry.depth();
            let path = entry.path().to_path_buf();
            let name = entry
                .file_name()
                .to_string_lossy()
                .to_string();
            let is_dir = entry.file_type().is_dir();

            // skip hidden dirs/files except root
            if name.starts_with('.') {
                continue;
            }
            // only show .md files and dirs
            if !is_dir && !name.ends_with(".md") {
                continue;
            }

            self.entries.push(VaultEntry {
                path,
                name,
                is_dir,
                depth,
                expanded: true,
            });
        }
        Ok(())
    }

    pub fn selected_entry(&self) -> Option<&VaultEntry> {
        self.entries.get(self.selected)
    }

    pub fn create_note(&self, parent: &Path, name: &str) -> Result<PathBuf> {
        let filename = if name.ends_with(".md") {
            name.to_string()
        } else {
            format!("{}.md", name)
        };
        let path = parent.join(&filename);
        fs::write(&path, format!("# {}\n\n", name.trim_end_matches(".md")))?;
        Ok(path)
    }

    pub fn create_folder(&self, parent: &Path, name: &str) -> Result<PathBuf> {
        let path = parent.join(name);
        fs::create_dir_all(&path)?;
        Ok(path)
    }

    pub fn delete(&self, path: &Path) -> Result<()> {
        if path.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
        Ok(())
    }

    pub fn rename(&self, path: &Path, new_name: &str) -> Result<PathBuf> {
        let new_path = path.parent().unwrap_or(path).join(new_name);
        fs::rename(path, &new_path)?;
        Ok(new_path)
    }

    pub fn move_to(&self, src: &Path, dest_dir: &Path) -> Result<PathBuf> {
        let file_name = src.file_name().unwrap();
        let dest = dest_dir.join(file_name);
        fs::rename(src, &dest)?;
        Ok(dest)
    }

    pub fn read_note(&self, path: &Path) -> Result<String> {
        Ok(fs::read_to_string(path)?)
    }

    pub fn write_note(&self, path: &Path, content: &str) -> Result<()> {
        fs::write(path, content)?;
        Ok(())
    }

    pub fn dirs(&self) -> Vec<PathBuf> {
        let mut dirs = vec![self.root.clone()];
        for e in &self.entries {
            if e.is_dir {
                dirs.push(e.path.clone());
            }
        }
        dirs
    }

    pub fn search(&self, query: &str) -> Vec<usize> {
        use fuzzy_matcher::FuzzyMatcher;
        use fuzzy_matcher::skim::SkimMatcherV2;
        let matcher = SkimMatcherV2::default();
        let q = query.to_lowercase();
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, e)| !e.is_dir)
            .filter_map(|(i, e)| {
                matcher
                    .fuzzy_match(&e.name.to_lowercase(), &q)
                    .map(|score| (i, score))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|(i, _)| i)
            .collect()
    }
}
