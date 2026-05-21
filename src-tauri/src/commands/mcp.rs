use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::State;
use uuid::Uuid;

use crate::core::error::AppError;
use crate::core::mcp_service;
use crate::core::skill_store::{McpServer, McpServerToolLink, SkillStore};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub config_path: String,
    pub is_active: bool,
    pub last_connected_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerToolLinkDto {
    pub id: String,
    pub mcp_server_id: String,
    pub tool_key: String,
    pub enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

fn map_server_to_dto(server: McpServer) -> McpServerDto {
    McpServerDto {
        id: server.id,
        name: server.name,
        description: server.description,
        config_path: server.config_path,
        is_active: server.is_active,
        last_connected_at: server.last_connected_at,
        created_at: server.created_at,
        updated_at: server.updated_at,
    }
}

fn map_link_to_dto(link: McpServerToolLink) -> McpServerToolLinkDto {
    McpServerToolLinkDto {
        id: link.id,
        mcp_server_id: link.mcp_server_id,
        tool_key: link.tool_key,
        enabled: link.enabled,
        created_at: link.created_at,
        updated_at: link.updated_at,
    }
}

#[tauri::command]
pub async fn get_mcp_servers(
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let servers = mcp_service::list_mcp_servers(&store)?;
        let links = mcp_service::get_mcp_server_links(&store)?;
        
        let servers_with_links: Vec<McpServerDto> = servers
            .into_iter()
            .map(|s| {
                let server_links: Vec<McpServerToolLink> = links
                    .iter()
                    .filter(|l| l.mcp_server_id == s.id)
                    .cloned()
                    .collect();
                let mut dto = map_server_to_dto(s);
                dto
            })
            .collect();
        Ok(servers_with_links)
    })
    .await?
}

#[tauri::command]
pub async fn get_mcp_server(
    id: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<Option<McpServerDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(server) = mcp_service::get_mcp_server(&store, &id)? {
            Ok(Some(map_server_to_dto(server)))
        } else {
            Ok(None)
        }
    })
    .await?
}

#[tauri::command]
pub async fn create_mcp_server(
    name: String,
    description: Option<String>,
    config_path: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<McpServerDto, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let now = chrono::Utc::now().timestamp_millis();
        let server = McpServer {
            id: Uuid::new_v4().to_string(),
            name,
            description,
            config_path,
            is_active: true,
            last_connected_at: None,
            created_at: now,
            updated_at: now,
        };
        mcp_service::save_mcp_server(&store, &server)?;
        Ok(map_server_to_dto(server))
    })
    .await?
}

#[tauri::command]
pub async fn update_mcp_server(
    id: String,
    name: String,
    description: Option<String>,
    config_path: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let now = chrono::Utc::now().timestamp_millis();
        if let Some(mut server) = mcp_service::get_mcp_server(&store, &id)? {
            server.name = name;
            server.description = description;
            server.config_path = config_path;
            server.updated_at = now;
            mcp_service::save_mcp_server(&store, &server)?;
        }
        Ok(())
    })
    .await?
}

#[tauri::command]
pub async fn delete_mcp_server(
    id: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || mcp_service::delete_mcp_server(&store, &id)).await?
}

#[tauri::command]
pub async fn set_mcp_server_active(
    id: String,
    is_active: bool,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(mut server) = mcp_service::get_mcp_server(&store, &id)? {
            server.is_active = is_active;
            server.updated_at = chrono::Utc::now().timestamp_millis();
            mcp_service::save_mcp_server(&store, &server)?;
        }
        Ok(())
    })
    .await?
}

#[tauri::command]
pub async fn link_mcp_server_to_tool(
    mcp_server_id: String,
    tool_key: String,
    enabled: bool,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let now = chrono::Utc::now().timestamp_millis();
        let link = McpServerToolLink {
            id: Uuid::new_v4().to_string(),
            mcp_server_id,
            tool_key,
            enabled,
            created_at: now,
            updated_at: now,
        };
        store.save_mcp_server_link(&link)
    })
    .await?
}

#[tauri::command]
pub async fn unlink_mcp_server_from_tool(
    mcp_server_id: String,
    tool_key: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        store.delete_mcp_server_link(&mcp_server_id, &tool_key)
    })
    .await?
}

#[tauri::command]
pub async fn set_mcp_server_tool_enabled(
    mcp_server_id: String,
    tool_key: String,
    enabled: bool,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(mut link) = store.get_mcp_server_link(&mcp_server_id, &tool_key)? {
            link.enabled = enabled;
            link.updated_at = chrono::Utc::now().timestamp_millis();
            store.save_mcp_server_link(&link)?;
        }
        Ok(())
    })
    .await?
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpConfigSyncResult {
    pub added: i32,
    pub updated: i32,
    pub removed: i32,
}

#[tauri::command]
pub async fn sync_mcp_config_with_result(
    store: State<'_, Arc<SkillStore>>,
) -> Result<McpConfigSyncResult, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        mcp_service::sync_mcp_config(&store)
    })
    .await?
}

#[tauri::command]
pub async fn sync_mcp_config(
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        mcp_service::sync_mcp_config(&store).map(|_| ())
    })
    .await?
}

#[tauri::command]
pub async fn scan_existing_mcp_servers(
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let servers = mcp_service::scan_existing_mcp_servers(&store)?;
        Ok(servers.into_iter().map(map_server_to_dto).collect())
    })
    .await?
}

#[tauri::command]
pub async fn get_tool_mcp_servers(
    tool_key: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let servers = mcp_service::get_tool_mcp_servers(&store, &tool_key)?;
        Ok(servers.into_iter().map(map_server_to_dto).collect())
    })
    .await?
}

#[tauri::command]
pub async fn get_mcp_server_tools(
    mcp_server_id: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<String>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let links = store.get_mcp_servers_for_tool_internal(&mcp_server_id)?;
        Ok(links.into_iter().map(|l| l.tool_key).collect())
    })
    .await?
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerWithTools {
    pub server: McpServerDto,
    pub available_tools: Vec<String>,
}

#[tauri::command]
pub async fn get_mcp_servers_with_tools(
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerWithTools>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let servers = mcp_service::list_mcp_servers(&store)?;
        let links = mcp_service::get_mcp_server_links(&store)?;
        
        let result: Vec<McpServerWithTools> = servers
            .into_iter()
            .map(|s| {
                let server_links: Vec<_> = links
                    .iter()
                    .filter(|l| l.mcp_server_id == s.id)
                    .collect();
                McpServerWithTools {
                    server: map_server_to_dto(s),
                    available_tools: server_links.iter().map(|l| l.tool_key.clone()).collect(),
                }
            })
            .collect();
        Ok(result)
    })
    .await?
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConnectionStatus {
    pub id: String,
    pub is_connected: bool,
    pub last_error: Option<String>,
}

#[tauri::command]
pub async fn test_mcp_server_connection(
    id: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<McpServerConnectionStatus, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(server) = mcp_service::get_mcp_server(&store, &id)? {
            let config_path = std::path::Path::new(&server.config_path);
            let is_connected = config_path.exists();
            Ok(McpServerConnectionStatus {
                id,
                is_connected,
                last_error: if is_connected { None } else { Some("Config file not found".to_string()) },
            })
        } else {
            Ok(McpServerConnectionStatus {
                id,
                is_connected: false,
                last_error: Some("Server not found".to_string()),
            })
        }
    })
    .await?
}
