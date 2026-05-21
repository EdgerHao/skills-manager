use super::error::AppError;
use super::skill_store::{McpServer, McpServerToolLink, SkillStore};
use super::tool_adapters;
use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct McpConfigSyncResult {
    pub added: i32,
    pub updated: i32,
    pub removed: i32,
}

pub fn get_central_mcp_dir(store: &SkillStore) -> Result<PathBuf> {
    let repo_path = store.get_central_repo_path()?;
    Ok(repo_path.join("mcp"))
}

pub fn ensure_central_mcp_dir(store: &SkillStore) -> Result<PathBuf> {
    let mcp_dir = get_central_mcp_dir(store)?;
    if !mcp_dir.exists() {
        std::fs::create_dir_all(&mcp_dir)
            .map_err(|e| AppError::internal(format!("Failed to create MCP directory: {}", e)))?;
    }
    Ok(mcp_dir)
}

pub fn list_mcp_servers(store: &SkillStore) -> Result<Vec<McpServer>> {
    store.get_all_mcp_servers()
}

pub fn get_mcp_server(store: &SkillStore, id: &str) -> Result<Option<McpServer>> {
    store.get_mcp_server(id)
}

pub fn save_mcp_server(store: &SkillStore, server: &McpServer) -> Result<()> {
    store.save_mcp_server(server)
}

pub fn delete_mcp_server(store: &SkillStore, id: &str) -> Result<()> {
    store.delete_mcp_server(id)
}

pub fn get_mcp_server_links(store: &SkillStore) -> Result<Vec<McpServerToolLink>> {
    store.get_all_mcp_server_links()
}

pub fn update_mcp_server_link(store: &SkillStore, link: &McpServerToolLink) -> Result<()> {
    store.save_mcp_server_link(link)
}

pub fn get_tool_mcp_servers(store: &SkillStore, tool_key: &str) -> Result<Vec<McpServer>> {
    let links = store.get_mcp_servers_for_tool(tool_key)?;
    let mut servers = Vec::new();
    for link in links {
        if let Some(server) = store.get_mcp_server(&link.mcp_server_id)? {
            servers.push(server);
        }
    }
    Ok(servers)
}

pub fn sync_mcp_to_tool(store: &SkillStore, tool_key: &str) -> Result<()> {
    let adapter = tool_adapters::find_adapter_with_store(store, tool_key)
        .ok_or_else(|| AppError::invalid_input(format!("Tool not found: {}", tool_key)))?;
    
    let tool_mcp_dir = adapter.mcp_config_dir()
        .ok_or_else(|| AppError::invalid_input(format!("Tool does not support MCP: {}", tool_key)))?;
    
    let links = store.get_mcp_servers_for_tool(tool_key)?;
    
    if !tool_mcp_dir.exists() {
        std::fs::create_dir_all(&tool_mcp_dir)
            .map_err(|e| AppError::internal(format!("Failed to create tool MCP directory: {}", e)))?;
    }
    
    let servers: Vec<&McpServer> = links
        .iter()
        .filter(|link| link.enabled)
        .filter_map(|link| store.get_mcp_server(&link.mcp_server_id).transpose().ok().flatten())
        .filter(|s| s.is_active)
        .collect();
    
    let servers_json = serde_json::to_string_pretty(&servers)
        .map_err(|e| AppError::internal(format!("Failed to serialize MCP servers: {}", e)))?;
    
    let target_file = tool_mcp_dir.join("servers.json");
    std::fs::write(&target_file, servers_json)
        .map_err(|e| AppError::internal(format!("Failed to write MCP config: {}", e)))?;
    
    Ok(())
}

pub fn sync_mcp_config(store: &SkillStore) -> Result<McpConfigSyncResult> {
    let servers = store.get_all_mcp_servers()?;
    let links = store.get_all_mcp_server_links()?;
    
    let mut added = 0;
    let mut updated = 0;
    
    for link in &links {
        if link.enabled {
            if let Some(server) = store.get_mcp_server(&link.mcp_server_id)? {
                if server.is_active {
                    if let Ok(adapter) = tool_adapters::find_adapter_with_store(store, &link.tool_key) {
                        if adapter.mcp_config_dir().is_some() {
                            sync_mcp_to_tool(store, &link.tool_key)?;
                            updated += 1;
                        }
                    }
                }
            }
        }
    }
    
    Ok(McpConfigSyncResult { added, updated, removed: 0 })
}

pub fn scan_existing_mcp_servers(store: &SkillStore) -> Result<Vec<McpServer>> {
    let mut servers = Vec::new();
    let home = dirs::home_dir();
    
    if let Some(home) = home {
        let common_paths = vec![
            (home.join(".claude/mcp"), "Claude Code MCP".to_string()),
            (home.join(".config/mcp"), "MCP Config".to_string()),
            (home.join(".mcp"), "Global MCP".to_string()),
        ];
        
        for (path, name) in common_paths {
            if path.exists() {
                if let Ok(entries) = std::fs::read_dir(&path) {
                    for entry in entries.filter_map(|e| e.ok()) {
                        let file_path = entry.path();
                        if file_path.is_file() && file_path.extension().map(|e| e == "json").unwrap_or(false) {
                            let now = chrono::Utc::now().timestamp_millis();
                            servers.push(McpServer {
                                id: uuid::Uuid::new_v4().to_string(),
                                name: format!("{} - {}", name, file_path.file_stem().unwrap_or_default().to_string_lossy()),
                                description: Some(format!("Scanned from {:?}", file_path)),
                                config_path: file_path.to_string_lossy().into_owned(),
                                is_active: true,
                                last_connected_at: None,
                                created_at: now,
                                updated_at: now,
                            });
                        }
                    }
                }
            }
        }
    }
    
    Ok(servers)
}
