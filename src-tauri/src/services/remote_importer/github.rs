use super::{RemoteRepository, RepoInfo};
use flate2::read::GzDecoder;
use serde::Deserialize;
use std::path::Path;
use tar::Archive;

pub struct GithubImporter;

#[derive(Deserialize)]
struct RepoResponse {
    default_branch: String,
}

/// Fetch the default branch name from GitHub API
fn fetch_default_branch(repo_info: &RepoInfo) -> Result<String, String> {
    let api_url = format!(
        "https://api.github.com/repos/{}/{}",
        repo_info.owner, repo_info.repo
    );

    let client = reqwest::blocking::Client::new();
    let response = client
        .get(&api_url)
        .header("User-Agent", "spore-agent-platform")
        .send()
        .map_err(|e| format!("获取仓库信息失败: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("获取仓库信息失败: HTTP {}", response.status()));
    }

    let repo: RepoResponse = response
        .json()
        .map_err(|e| format!("解析仓库信息失败: {}", e))?;

    Ok(repo.default_branch)
}

impl RemoteRepository for GithubImporter {
    fn download_and_extract(&self, repo_info: &RepoInfo, dest_dir: &Path) -> Result<(), String> {
        let branch = fetch_default_branch(repo_info)?;
        let url = format!(
            "https://github.com/{}/{}/archive/refs/heads/{}.tar.gz",
            repo_info.owner, repo_info.repo, branch
        );

        let response = reqwest::blocking::get(&url).map_err(|e| format!("下载仓库失败: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("下载仓库失败: HTTP {}", response.status()));
        }

        extract_tar_gz(response, dest_dir)
    }
}

fn extract_tar_gz(response: reqwest::blocking::Response, dest_dir: &Path) -> Result<(), String> {
    let bytes = response
        .bytes()
        .map_err(|e| format!("读取响应失败: {}", e))?;

    let decoder = GzDecoder::new(bytes.as_ref());
    let mut archive = Archive::new(decoder);

    archive
        .unpack(dest_dir)
        .map_err(|e| format!("解压归档文件失败: {}", e))?;

    Ok(())
}

/// Parse a GitHub URL into owner/repo
pub fn parse_url(url: &str) -> Result<RepoInfo, String> {
    let url = url.trim_end_matches('/');

    // Handle various GitHub URL formats
    let path = if url.starts_with("https://github.com/") {
        url.strip_prefix("https://github.com/").unwrap()
    } else if url.starts_with("http://github.com/") {
        url.strip_prefix("http://github.com/").unwrap()
    } else if url.starts_with("github.com/") {
        url.strip_prefix("github.com/").unwrap()
    } else {
        return Err("不支持的 GitHub URL 格式".to_string());
    };

    // Remove .git suffix if present
    let path = path.strip_suffix(".git").unwrap_or(path);

    let parts: Vec<&str> = path.split('/').collect();
    if parts.len() < 2 {
        return Err("无法解析仓库信息，格式应为: owner/repo".to_string());
    }

    Ok(RepoInfo {
        owner: parts[0].to_string(),
        repo: parts[1].to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_github_url() {
        assert_eq!(
            parse_url("https://github.com/owner/repo").unwrap(),
            RepoInfo {
                owner: "owner".to_string(),
                repo: "repo".to_string()
            }
        );

        assert_eq!(
            parse_url("https://github.com/owner/repo.git").unwrap(),
            RepoInfo {
                owner: "owner".to_string(),
                repo: "repo".to_string()
            }
        );

        assert_eq!(
            parse_url("github.com/owner/repo").unwrap(),
            RepoInfo {
                owner: "owner".to_string(),
                repo: "repo".to_string()
            }
        );

        assert!(parse_url("https://gitlab.com/owner/repo").is_err());
    }
}
