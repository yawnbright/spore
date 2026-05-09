use serde::Serialize;

/// Result of executing a tool.
#[derive(Debug, Serialize, Clone)]
pub struct ToolResult {
    pub content: String,
    pub is_error: bool,
}

/// A tool handler function. Takes the agent's workspace directory and
/// parsed JSON arguments, returns a ToolResult.
pub type ToolHandler = fn(agent_dir: &str, args: &serde_json::Value) -> ToolResult;

/// Definition of a tool that can be sent to the LLM API.
#[derive(Debug, Clone, Serialize)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ToolFunction,
    #[serde(skip)]
    pub handler: Option<ToolHandler>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// Registry of all available tools.
pub struct ToolRegistry {
    tools: Vec<ToolDefinition>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self { tools: Vec::new() }
    }

    pub fn register(&mut self, tool: ToolDefinition) {
        self.tools.push(tool);
    }

    /// Get all tool definitions for the LLM API request (without handlers).
    pub fn definitions(&self) -> Vec<serde_json::Value> {
        self.tools
            .iter()
            .map(|t| {
                serde_json::json!({
                    "type": t.tool_type,
                    "function": {
                        "name": t.function.name,
                        "description": t.function.description,
                        "parameters": t.function.parameters,
                    }
                })
            })
            .collect()
    }

    /// Execute a tool by name.
    pub fn execute(&self, name: &str, agent_dir: &str, args: &serde_json::Value) -> ToolResult {
        match self.tools.iter().find(|t| t.function.name == name) {
            Some(tool) => {
                if let Some(handler) = tool.handler {
                    handler(agent_dir, args)
                } else {
                    ToolResult {
                        content: format!("Tool '{}' has no handler", name),
                        is_error: true,
                    }
                }
            }
            None => ToolResult {
                content: format!("Unknown tool: '{}'", name),
                is_error: true,
            },
        }
    }
}

/// Build the default tool registry with all system tools.
pub fn build_default_registry() -> ToolRegistry {
    let mut registry = ToolRegistry::new();
    super::file_tools::register_tools(&mut registry);
    registry
}
