mod github;

use std::path::{Path, PathBuf};

/// Represents a parsed repository URL
#[derive(Debug, Clone, PartialEq)]
pub struct RepoInfo {
    pub owner: String,
    pub repo: String,
}

/// RAII wrapper for temporary directory that cleans up on drop
struct TempDir(PathBuf);

impl TempDir {
    /// Create a temporary directory under the given base directory
    fn new(base_dir: &Path) -> Result<Self, String> {
        let path = base_dir.join(".tmp").join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir_all(&path).map_err(|e| format!("创建临时目录失败: {}", e))?;
        Ok(Self(path))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Trait for remote repository importers
pub trait RemoteRepository {
    /// Download the repository archive and extract to the given directory
    fn download_and_extract(&self, repo_info: &RepoInfo, dest_dir: &Path) -> Result<(), String>;
}

/// Parse a GitHub URL into owner/repo
pub fn parse_github_url(url: &str) -> Result<RepoInfo, String> {
    github::parse_url(url)
}

/// Import an agent from a remote repository URL
pub fn import_from_remote(url: &str, workspace_base: &str) -> Result<crate::models::Agent, String> {
    let repo_info = parse_github_url(url)?;

    // Use workspace_base's parent as the temp directory base
    let base_dir = Path::new(workspace_base);
    let temp_dir = TempDir::new(base_dir)?;

    // Download and extract
    let importer = github::GithubImporter;
    importer.download_and_extract(&repo_info, temp_dir.path())?;

    // Find the extracted directory (GitHub archives contain a single root directory)
    let entries: Vec<_> = std::fs::read_dir(temp_dir.path())
        .map_err(|e| format!("读取临时目录失败: {}", e))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .collect();

    let source_dir = if entries.len() == 1 {
        entries[0].path()
    } else {
        temp_dir.path().to_path_buf()
    };

    // Import the agent using the existing agent_loader
    let agent =
        crate::services::agent_loader::import_agent(&source_dir.to_string_lossy(), workspace_base)?;

    // temp_dir is automatically cleaned up when it goes out of scope

    Ok(agent)
}
