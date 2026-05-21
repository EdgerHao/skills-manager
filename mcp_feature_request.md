---
name: 功能建议：增加 MCP (Model Context Protocol) 统一管理
about: 建议在 Skills Manager 中增加对 MCP 服务器的发现、配置和管理功能
title: "Feature Request: MCP (Model Context Protocol) 统一管理"
labels: enhancement
assignees: ""
---

## 想要什么？

### 功能概述
在 Skills Manager 中增加对 MCP (Model Context Protocol) 服务器的统一管理功能，包括：
1. MCP 服务器的发现、配置和管理
2. 跨工具的 MCP 服务器同步
3. MCP 配置的版本控制和备份
4. 集成到现有的 Preset 和 Scenario 系统中

### 问题背景
MCP 正在成为 AI 助手访问外部工具和资源的标准协议，越来越多的工具（如 Claude Code、Trae IDE 等）都开始支持 MCP。目前用户需要在每个工具中单独配置 MCP 服务器，配置分散且难以管理。

### 具体功能建议

#### 1. MCP 服务器管理
- 新增一个专门的 MCP 管理界面（类似于当前的 Skills 管理）
- 支持从常用位置自动发现 MCP 服务器（如 `~/.mcp/`、项目本地的 MCP 配置等）
- 支持手动添加、编辑和删除 MCP 服务器配置
- 支持验证 MCP 服务器的连接性
- 支持查看 MCP 服务器提供的工具列表

#### 2. 工具适配器更新
为现有支持 MCP 的工具（或未来会支持的工具）添加 MCP 配置同步功能：
- 每个 ToolAdapter 应新增 `mcp_config_dir` 字段，指定该工具的 MCP 配置存储位置
- 支持从中央 MCP 配置同步到各个工具的配置目录
- 支持从各个工具导入现有的 MCP 配置

#### 3. Preset 和 Scenario 集成
- Preset 支持包含 MCP 服务器配置
- Scenario 支持包含项目级别的 MCP 配置
- 应用 Preset/Scenario 时同时同步 Skills 和 MCP 配置

#### 4. MCP 配置格式
建议在中央仓库（默认为 `~/.skills-manager/`）中新增 `mcp/` 目录：
```
~/.skills-manager/
├── skills/           # 现有 skills 目录
├── mcp/              # 新增 mcp 目录
│   ├── servers.json  # 全局 MCP 服务器配置
│   └── presets/      # MCP preset 配置
```

#### 5. 配置同步策略
- 类似 Skills 的同步模式，支持软链接和复制两种方式
- 支持工具特定的 MCP 配置覆盖
- 支持项目级别的 MCP 配置（类似 Project Workspace）

#### 6. UI 设计建议
- 在侧边栏新增 "MCP Servers" 入口
- MCP 服务器卡片展示基本信息（名称、状态、工具数量等）
- 支持批量操作（启用/禁用、导出、删除）
- 在 Settings 页面新增 MCP 相关配置选项

### 技术实现建议

#### Rust 后端
1. 新增 `mcp/` 模块，包含：
   - `mcp_service.rs` - MCP 配置管理服务
   - `mcp_adapters.rs` - 各工具的 MCP 配置适配器
2. 更新 `tool_adapters.rs`，为支持 MCP 的工具添加 `mcp_config_dir` 字段
3. 更新 `skill_store.rs`，添加 MCP 配置相关的数据库表
4. 更新 `commands/` 模块，新增 MCP 相关的 Tauri 命令

#### React 前端
1. 新增 `components/McpServerCard.tsx` - MCP 服务器卡片组件
2. 新增 `views/McpServers.tsx` - MCP 服务器管理页面
3. 更新 `context/AppContext.tsx`，添加 MCP 相关状态
4. 更新国际化文件，添加 MCP 相关翻译

### 优先级建议
1. 高优先级：基础的 MCP 配置管理和跨工具同步
2. 中优先级：Preset/Scenario 集成
3. 低优先级：MCP 服务器连接验证和工具列表展示

### 参考资源
- MCP 官方文档：https://modelcontextprotocol.io/
- MCP 服务器示例：https://github.com/modelcontextprotocol/servers
