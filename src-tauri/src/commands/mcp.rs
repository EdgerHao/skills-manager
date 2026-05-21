use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::State;

use crate::core::error::AppError;
use crate::core::mcp_service;
use crate::core::skill_store::{McpServer, McpServerToolLink, SkillStore};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerDto {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub command: String,
    pub args: Vec<String>,
    pub env: HashMap<String, String>,
    pub enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerToolLinkDto {
    pub server_id: String,
    pub tool_key: String,
    pub enabled: bool,
    pub synced_at: Option<i64>,
}

#[tauri::command]
pub async fn get_mcp_servers(
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let servers = mcp_service::list_mcp_servers(&store)?;
        let dtos: Vec<McpServerDto> = servers
            .into_iter()
            .map(|s| McpServerDto {
                id: s.id,
                name: s.name,
                description: s.description,
                command: s.command,
                args: s.args,
                env: s.env,
                enabled: s.enabled,
                created_at: s.created_at,
                updated_at: s.updated_at,
            })
            .collect();
        Ok(dtos)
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
            Ok(Some(McpServerDto {
                id: server.id,
                name: server.name,
                description: server.description,
                command: server.command,
                args: server.args,
                env: server.env,
                enabled: server.enabled,
                created_at: server.created_at,
                updated_at: server.updated_at,
            }))
        } else {
            Ok(None)
        }
    })
    .await?
}

#[tauri::command]
pub async fn save_mcp_server(
    server: McpServerDto,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let now = chrono::Utc::now().timestamp_millis();
        let mcp_server = McpServer {
            id: server.id.clone(),
            name: server.name,
            description: server.description,
            command: server.command,
            args: server.args,
            env: server.env,
            enabled: server.enabled,
            created_at: server.created_at.max(now),
            updated_at: now,
        };
        mcp_service::save_mcp_server(&store, &mcp_server)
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
pub async fn get_mcp_server_links(
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerToolLinkDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let links = mcp_service::get_mcp_server_links(&store)?;
        let dtos: Vec<McpServerToolLinkDto> = links
            .into_iter()
            .map(|l| McpServerToolLinkDto {
                server_id: l.server_id,
                tool_key: l.tool_key,
                enabled: l.enabled,
                synced_at: l.synced_at,
            })
            .collect();
        Ok(dtos)
    })
    .await?
}

#[tauri::command]
pub async fn get_mcp_servers_for_tool(
    tool_key: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<Vec<McpServerToolLinkDto>, AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let links = store.get_mcp_servers_for_tool(&tool_key)?;
        let dtos: Vec<McpServerToolLinkDto> = links
            .into_iter()
            .map(|l| McpServerToolLinkDto {
                server_id: l.server_id,
                tool_key: l.tool_key,
                enabled: l.enabled,
                synced_at: l.synced_at,
            })
            .collect();
        Ok(dtos)
    })
    .await?
}

#[tauri::command]
pub async fn update_mcp_server_link(
    link: McpServerToolLinkDto,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mcp_link = McpServerToolLink {
            server_id: link.server_id,
            tool_key: link.tool_key,
            enabled: link.enabled,
            synced_at: link.synced_at,
        };
        mcp_service::update_mcp_server_link(&store, &mcp_link)
    })
    .await?
}

#[tauri::command]
pub async fn sync_mcp_to_tool(
    tool_key: String,
    store: State<'_, Arc<SkillStore>>,
) -> Result<(), AppError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || mcp_service::sync_mcp_to_tool(&store, &tool_key)).await?
}

#[tauri::command]
pub async fn scan_existing_mcp_configs() -> Result<Vec<(String, String)>, AppError> {
    let configs = mcp_service::scan_for_existing_mcp_configs();
    Ok(configs
        .into_iter()
        .map(|(s, p)| (s, p.to_string_lossy().to_string()))
        .collect())
}
