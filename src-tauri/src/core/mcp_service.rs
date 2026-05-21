use super::error::AppError;
use super::skill_store::{McpServer, McpServerToolLink, SkillStore};
use super::tool_adapters;
use anyhow::Result;
use std::path::PathBuf;

/// Gets the central MCP configuration directory
pub fn get_central_mcp_dir(store: &SkillStore) -> Result<PathBuf> {
    let repo_path = store.get_central_repo_path()?;
    Ok(repo_path.join("mcp"))
}

/// Ensures the central MCP directory exists
pub fn ensure_central_mcp_dir(store: &SkillStore) -> Result<PathBuf> {
    let mcp_dir = get_central_mcp_dir(store)?;
    if !mcp_dir.exists() {
        std::fs::create_dir_all(&mcp_dir)
            .map_err(|e| AppError::internal(format!("Failed to create MCP directory: {}", e)))?;
    }
    Ok(mcp_dir)
}

/// Lists all MCP servers from the central store
pub fn list_mcp_servers(store: &SkillStore) -> Result<Vec<McpServer>> {
    store.get_all_mcp_servers()
}

/// Gets a single MCP server by ID
pub fn get_mcp_server(store: &SkillStore, id: &str) -> Result<Option<McpServer>> {
    store.get_mcp_server(id)
}

/// Adds or updates an MCP server
pub fn save_mcp_server(store: &SkillStore, server: &McpServer) -> Result<()> {
    store.save_mcp_server(server)
}

/// Deletes an MCP server
pub fn delete_mcp_server(store: &SkillStore, id: &str) -> Result<()> {
    store.delete_mcp_server(id)
}

/// Gets all MCP server tool links
pub fn get_mcp_server_links(store: &SkillStore) -> Result<Vec<McpServerToolLink>> {
    store.get_all_mcp_server_links()
}

/// Updates an MCP server tool link
pub fn update_mcp_server_link(store: &SkillStore, link: &McpServerToolLink) -> Result<()> {
    store.save_mcp_server_link(link)
}

/// Syncs MCP server configurations to a specific tool
pub fn sync_mcp_to_tool(store: &SkillStore, tool_key: &str) -> Result<()> {
    let adapter = tool_adapters::find_adapter_with_store(store, tool_key)
        .ok_or_else(|| AppError::invalid_input(format!("Tool not found: {}", tool_key)))?;
    
    let tool_mcp_dir = adapter.mcp_config_dir()
        .ok_or_else(|| AppError::invalid_input(format!("Tool does not support MCP: {}", tool_key)))?;
    
    let links = store.get_mcp_servers_for_tool(tool_key)?;
    let central_dir = ensure_central_mcp_dir(store)?;
    
    // Create the tool's MCP directory if needed
    if !tool_mcp_dir.exists() {
        std::fs::create_dir_all(&tool_mcp_dir)
            .map_err(|e| AppError::internal(format!("Failed to create tool MCP directory: {}", e)))?;
    }
    
    // For now, we'll just store a simple servers.json file
    // In a real implementation, this would handle the specific format each tool expects
    let servers = links
        .into_iter()
        .filter(|link| link.enabled)
        .filter_map(|link| store.get_mcp_server(&link.server_id).transpose())
        .collect::<Result<Vec<_>>>()?;
    
    let servers_json = serde_json::to_string_pretty(&servers)
        .map_err(|e| AppError::internal(format!("Failed to serialize MCP servers: {}", e)))?;
    
    let target_file = tool_mcp_dir.join("servers.json");
    std::fs::write(&target_file, servers_json)
        .map_err(|e| AppError::internal(format!("Failed to write MCP config: {}", e)))?;
    
    Ok(())
}

/// Scans common locations for existing MCP configurations
pub fn scan_for_existing_mcp_configs() -> Vec<(String, PathBuf)> {
    let mut results = Vec::new();
    let home = dirs::home_dir();
    
    if let Some(home) = home {
        // Common MCP config locations
        let common_paths = vec![
            home.join(".claude/mcp"),
            home.join(".config/mcp"),
            home.join(".mcp"),
        ];
        
        for path in common_paths {
            if path.exists() {
                results.push((path.to_string_lossy().into_owned(), path));
            }
        }
    }
    
    results
}
