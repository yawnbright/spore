use super::registry::{ToolDefinition, ToolFunction, ToolRegistry, ToolResult};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Validate and resolve a path within the agent's workspace.
fn safe_resolve(agent_dir: &str, relative_path: &str) -> Result<std::path::PathBuf, String> {
    if relative_path.contains("..") {
        return Err("路径不合法: 包含 '..'".to_string());
    }
    if relative_path.is_empty() {
        return Err("路径不能为空".to_string());
    }

    let base = Path::new(agent_dir);
    let resolved = base.join(relative_path);

    // For existing paths, canonicalize to prevent traversal
    if resolved.exists() {
        let canonical = resolved
            .canonicalize()
            .map_err(|e| format!("路径解析失败: {}", e))?;
        let canonical_base = base
            .canonicalize()
            .map_err(|e| format!("工作区路径解析失败: {}", e))?;
        if !canonical.starts_with(&canonical_base) {
            return Err("路径越权: 不能访问工作区以外的文件".to_string());
        }
        return Ok(canonical);
    }

    // For new paths, find the nearest existing ancestor and validate it
    let canonical_base = base
        .canonicalize()
        .map_err(|e| format!("工作区路径解析失败: {}", e))?;

    let mut ancestor = resolved.parent();
    while let Some(dir) = ancestor {
        if dir.exists() {
            let canonical_ancestor = dir
                .canonicalize()
                .map_err(|e| format!("路径解析失败: {}", e))?;
            if !canonical_ancestor.starts_with(&canonical_base) {
                return Err("路径越权: 不能访问工作区以外的文件".to_string());
            }
            return Ok(resolved);
        }
        ancestor = dir.parent();
    }

    Err("无法解析路径: 工作区不存在".to_string())
}

fn get_string_arg(args: &Value, key: &str) -> Result<String, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| format!("缺少参数 '{}'", key))
}

fn get_optional_string_arg(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(|v| v.as_str()).map(|s| s.to_string())
}

// ── read_file ──

fn handle_read_file(agent_dir: &str, args: &Value) -> ToolResult {
    let path = match get_string_arg(args, "path") {
        Ok(p) => p,
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    let full_path = match safe_resolve(agent_dir, &path) {
        Ok(p) => p,
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    if !full_path.exists() {
        return ToolResult {
            content: "文件不存在".to_string(),
            is_error: true,
        };
    }

    if full_path.is_dir() {
        return ToolResult {
            content: "不能读取目录，请使用 list_directory".to_string(),
            is_error: true,
        };
    }

    // Check file size (limit to 1MB for safety)
    if let Ok(metadata) = fs::metadata(&full_path) {
        if metadata.len() > 1_048_576 {
            return ToolResult {
                content: "文件过大（超过1MB），请读取部分内容".to_string(),
                is_error: true,
            };
        }
    }

    match fs::read_to_string(&full_path) {
        Ok(content) => ToolResult {
            content,
            is_error: false,
        },
        Err(e) => ToolResult {
            content: format!("读取失败: {}", e),
            is_error: true,
        },
    }
}

// ── write_file ──

fn handle_write_file(agent_dir: &str, args: &Value) -> ToolResult {
    let path = match get_string_arg(args, "path") {
        Ok(p) => p,
        Err(e) => return ToolResult { content: e, is_error: true },
    };
    let content = match get_string_arg(args, "content") {
        Ok(c) => c,
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    let full_path = match safe_resolve(agent_dir, &path) {
        Ok(p) => p,
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    // Ensure parent directory exists
    if let Some(parent) = full_path.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return ToolResult {
                content: format!("创建目录失败: {}", e),
                is_error: true,
            };
        }
    }

    match fs::write(&full_path, content) {
        Ok(_) => ToolResult {
            content: format!("已写入 {}", path),
            is_error: false,
        },
        Err(e) => ToolResult {
            content: format!("写入失败: {}", e),
            is_error: true,
        },
    }
}

// ── list_directory ──

fn handle_list_directory(agent_dir: &str, args: &Value) -> ToolResult {
    let path = get_optional_string_arg(args, "path").unwrap_or_default();

    let full_path = match safe_resolve(agent_dir, &path) {
        Ok(p) => p,
        Err(_) => {
            // If path is empty, use agent_dir directly
            std::path::PathBuf::from(agent_dir)
        }
    };

    // If path is empty, just use agent_dir
    let full_path = if path.is_empty() {
        std::path::PathBuf::from(agent_dir)
    } else {
        full_path
    };

    if !full_path.exists() || !full_path.is_dir() {
        return ToolResult {
            content: "目录不存在".to_string(),
            is_error: true,
        };
    }

    let entries = match fs::read_dir(&full_path) {
        Ok(e) => e,
        Err(e) => {
            return ToolResult {
                content: format!("读取目录失败: {}", e),
                is_error: true,
            }
        }
    };

    let mut items: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }
        let suffix = if entry.path().is_dir() { "/" } else { "" };
        items.push(format!("{}{}", name, suffix));
    }

    items.sort();

    ToolResult {
        content: items.join("\n"),
        is_error: false,
    }
}

// ── search_files ──

fn handle_search_files(agent_dir: &str, args: &Value) -> ToolResult {
    let query = match get_string_arg(args, "query") {
        Ok(q) => q.to_lowercase(),
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    let search_path = get_optional_string_arg(args, "path").unwrap_or_default();
    let base = if search_path.is_empty() {
        std::path::PathBuf::from(agent_dir)
    } else {
        match safe_resolve(agent_dir, &search_path) {
            Ok(p) => p,
            Err(e) => return ToolResult { content: e, is_error: true },
        }
    };

    if !base.exists() || !base.is_dir() {
        return ToolResult {
            content: "搜索目录不存在".to_string(),
            is_error: true,
        };
    }

    let mut results: Vec<String> = Vec::new();
    search_recursive(&base, &base, &query, &mut results, 0);

    if results.is_empty() {
        ToolResult {
            content: "未找到匹配的文件".to_string(),
            is_error: false,
        }
    } else {
        ToolResult {
            content: results.join("\n"),
            is_error: false,
        }
    }
}

fn search_recursive(
    dir: &std::path::Path,
    base: &std::path::Path,
    query: &str,
    results: &mut Vec<String>,
    depth: u32,
) {
    if depth > 10 {
        return;
    }

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }

        let relative = entry
            .path()
            .strip_prefix(base)
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| name.clone());

        if name.to_lowercase().contains(query) {
            let suffix = if entry.path().is_dir() { "/" } else { "" };
            results.push(format!("{}{}", relative, suffix));
        }

        if entry.path().is_dir() {
            search_recursive(&entry.path(), base, query, results, depth + 1);
        }
    }
}

// ── copy_file ──

fn handle_copy_file(agent_dir: &str, args: &Value) -> ToolResult {
    let source = match get_string_arg(args, "source") {
        Ok(s) => s,
        Err(e) => return ToolResult { content: e, is_error: true },
    };
    let destination = match get_string_arg(args, "destination") {
        Ok(d) => d,
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    // Validate source path is absolute
    let source_path = Path::new(&source);
    if !source_path.is_absolute() {
        return ToolResult {
            content: "源路径必须是绝对路径".to_string(),
            is_error: true,
        };
    }

    // Check source file exists
    if !source_path.exists() {
        return ToolResult {
            content: "源文件不存在".to_string(),
            is_error: true,
        };
    }

    if source_path.is_dir() {
        return ToolResult {
            content: "不能拷贝目录，只能拷贝文件".to_string(),
            is_error: true,
        };
    }

    // Resolve destination path within workspace
    let dest_path = match safe_resolve(agent_dir, &destination) {
        Ok(p) => p,
        Err(e) => return ToolResult { content: e, is_error: true },
    };

    // Ensure parent directory exists
    if let Some(parent) = dest_path.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return ToolResult {
                content: format!("创建目标目录失败: {}", e),
                is_error: true,
            };
        }
    }

    // Copy file
    match fs::copy(source_path, &dest_path) {
        Ok(bytes) => ToolResult {
            content: format!("已拷贝 {} 字节到 {}", bytes, destination),
            is_error: false,
        },
        Err(e) => ToolResult {
            content: format!("拷贝失败: {}", e),
            is_error: true,
        },
    }
}

// ── Registration ──

pub fn register_tools(registry: &mut ToolRegistry) {
    registry.register(ToolDefinition {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "read_file".to_string(),
            description: "读取工作区中的文件内容。返回文件的完整文本内容。".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "相对于工作区根目录的文件路径"
                    }
                }
            }),
        },
        handler: Some(handle_read_file),
    });

    registry.register(ToolDefinition {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "write_file".to_string(),
            description: "将内容写入工作区中的文件。如果文件不存在会自动创建，包括必要的父目录。".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "required": ["path", "content"],
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "相对于工作区根目录的文件路径"
                    },
                    "content": {
                        "type": "string",
                        "description": "要写入的文本内容"
                    }
                }
            }),
        },
        handler: Some(handle_write_file),
    });

    registry.register(ToolDefinition {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "list_directory".to_string(),
            description: "列出工作区中指定目录的文件和子目录。不传 path 参数则列出工作区根目录。".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "相对于工作区根目录的目录路径，不传则为根目录"
                    }
                }
            }),
        },
        handler: Some(handle_list_directory),
    });

    registry.register(ToolDefinition {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "search_files".to_string(),
            description: "在工作区中按文件名搜索。返回匹配的文件和目录路径列表。".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "required": ["query"],
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "搜索关键词（不区分大小写）"
                    },
                    "path": {
                        "type": "string",
                        "description": "限定搜索范围的目录路径，不传则搜索整个工作区"
                    }
                }
            }),
        },
        handler: Some(handle_search_files),
    });

    registry.register(ToolDefinition {
        tool_type: "function".to_string(),
        function: ToolFunction {
            name: "copy_file".to_string(),
            description: "将文件从绝对路径拷贝到工作区中。用于保存用户上传的附件等场景。".to_string(),
            parameters: serde_json::json!({
                "type": "object",
                "required": ["source", "destination"],
                "properties": {
                    "source": {
                        "type": "string",
                        "description": "源文件的绝对路径"
                    },
                    "destination": {
                        "type": "string",
                        "description": "相对于工作区根目录的目标路径"
                    }
                }
            }),
        },
        handler: Some(handle_copy_file),
    });
}
