---
name: Feature Request: MCP (Model Context Protocol) Unified Management
about: Suggest adding MCP server discovery, configuration, and management capabilities to Skills Manager
title: "Feature Request: MCP (Model Context Protocol) Unified Management"
labels: enhancement
assignees: ""
---

## What would you like?

### Feature Overview
Add unified management capabilities for MCP (Model Context Protocol) servers to Skills Manager, including:
1. MCP server discovery, configuration, and management
2. Cross-tool MCP server synchronization
3. Version control and backup for MCP configurations
4. Integration with existing Preset and Scenario systems

### Background
MCP is becoming the standard protocol for AI assistants to access external tools and resources, with more tools (like Claude Code, Trae IDE, etc.) beginning to support MCP. Currently, users need to configure MCP servers separately in each tool, leading to fragmented and difficult-to-manage configurations.

### Specific Feature Suggestions

#### 1. MCP Server Management
- Add a dedicated MCP management interface (similar to the current Skills management)
- Support automatic discovery of MCP servers from common locations (e.g., `~/.mcp/`, project-local MCP configurations, etc.)
- Support manual addition, editing, and deletion of MCP server configurations
- Support validation of MCP server connectivity
- Support viewing the list of tools provided by MCP servers

#### 2. Tool Adapter Updates
Add MCP configuration synchronization capabilities for existing MCP-supported tools (or tools that will support MCP in the future):
- Each ToolAdapter should have a new `mcp_config_dir` field specifying where the tool stores its MCP configurations
- Support syncing from central MCP configuration to individual tool configuration directories
- Support importing existing MCP configurations from individual tools

#### 3. Preset and Scenario Integration
- Presets support including MCP server configurations
- Scenarios support including project-level MCP configurations
- When applying a Preset/Scenario, both Skills and MCP configurations are synchronized

#### 4. MCP Configuration Format
Suggest adding an `mcp/` directory to the central repository (default `~/.skills-manager/`):
```
~/.skills-manager/
├── skills/           # Existing skills directory
├── mcp/              # New mcp directory
│   ├── servers.json  # Global MCP server configuration
│   └── presets/      # MCP preset configurations
```

#### 5. Configuration Sync Strategy
- Similar to Skills sync modes, supporting both symlink and copy options
- Support tool-specific MCP configuration overrides
- Support project-level MCP configurations (similar to Project Workspace)

#### 6. UI Design Suggestions
- Add "MCP Servers" entry in the sidebar
- MCP server cards display basic information (name, status, tool count, etc.)
- Support bulk operations (enable/disable, export, delete)
- Add MCP-related configuration options in the Settings page

### Technical Implementation Suggestions

#### Rust Backend
1. Add a new `mcp/` module containing:
   - `mcp_service.rs` - MCP configuration management service
   - `mcp_adapters.rs` - MCP configuration adapters for each tool
2. Update `tool_adapters.rs` to add `mcp_config_dir` field for MCP-supported tools
3. Update `skill_store.rs` to add database tables related to MCP configurations
4. Update `commands/` module to add MCP-related Tauri commands

#### React Frontend
1. Add `components/McpServerCard.tsx` - MCP server card component
2. Add `views/McpServers.tsx` - MCP server management page
3. Update `context/AppContext.tsx` to add MCP-related state
4. Update i18n files to add MCP-related translations

### Priority Suggestions
1. High priority: Basic MCP configuration management and cross-tool sync
2. Medium priority: Preset/Scenario integration
3. Low priority: MCP server connection validation and tool list display

### Reference Resources
- MCP official documentation: https://modelcontextprotocol.io/
- MCP server examples: https://github.com/modelcontextprotocol/servers
