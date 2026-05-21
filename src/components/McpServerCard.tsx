import { useState } from "react";
import {
  Server,
  CheckCircle2,
  Circle,
  Pencil,
  Trash2,
  Link as LinkIcon,
  Loader2,
  X,
  Check,
  FolderOpen,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { open as dialogOpen, confirm as dialogConfirm } from "@tauri-apps/plugin-dialog";
import { cn } from "../utils";
import { AgentIcon } from "./AgentIcon";
import * as api from "../lib/tauri";
import type { McpServer, ToolInfo } from "../lib/tauri";

interface McpServerCardProps {
  server: McpServer;
  tools: ToolInfo[];
  onUpdate: () => void;
}

function compactHomePath(path: string) {
  return path
    .replace(/\/Users\/[^/]+/, "~")
    .replace(/\/home\/[^/]+/, "~")
    .replace(/^[A-Za-z]:\\Users\\[^\\]+/, "~");
}

export function McpServerCard({ server, tools, onUpdate }: McpServerCardProps) {
  const { t } = useTranslation();
  const [isEditing, setIsEditing] = useState(false);
  const [editName, setEditName] = useState(server.name);
  const [editDescription, setEditDescription] = useState(server.description || "");
  const [editConfigPath, setEditConfigPath] = useState(server.config_path);
  const [saving, setSaving] = useState(false);
  const [deleting, setDeleting] = useState(false);
  const [linkingTool, setLinkingTool] = useState(false);

  const linkedToolKeys = server.tool_links.map((link) => link.tool_key);
  const linkedTools = tools.filter((tool) => linkedToolKeys.includes(tool.key));

  const handleSaveEdit = async () => {
    if (!editName.trim() || !editConfigPath.trim()) {
      toast.error(t("mcp.nameAndPathRequired"));
      return;
    }
    setSaving(true);
    try {
      await api.updateMcpServer(
        server.id,
        editName.trim(),
        editDescription.trim() || null,
        editConfigPath.trim()
      );
      toast.success(t("mcp.serverUpdated"));
      setIsEditing(false);
      onUpdate();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async () => {
    const confirmed = await dialogConfirm(
      t("mcp.deleteConfirm", { name: server.name }),
      { title: t("common.delete"), kind: "warning" }
    );
    if (!confirmed) return;
    setDeleting(true);
    try {
      await api.deleteMcpServer(server.id);
      toast.success(t("mcp.serverDeleted"));
      onUpdate();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setDeleting(false);
    }
  };

  const handleToggleActive = async () => {
    try {
      await api.setMcpServerActive(server.id, !server.is_active);
      toast.success(server.is_active ? t("mcp.serverDeactivated") : t("mcp.serverActivated"));
      onUpdate();
    } catch (e) {
      toast.error(String(e));
    }
  };

  const handleBrowseConfigPath = async () => {
    const selected = await dialogOpen({
      filters: [{ name: "JSON", extensions: ["json"] }],
      multiple: false,
    });
    if (selected && typeof selected === "string") {
      setEditConfigPath(selected);
    }
  };

  const handleUnlinkTool = async (toolKey: string) => {
    try {
      await api.unlinkMcpServerFromTool(server.id, toolKey);
      toast.success(t("mcp.toolUnlinked"));
      onUpdate();
    } catch (e) {
      toast.error(String(e));
    }
  };

  const handleLinkTool = async (toolKey: string) => {
    setLinkingTool(true);
    try {
      await api.linkMcpServerToTool(server.id, toolKey, true);
      toast.success(t("mcp.toolLinked"));
      onUpdate();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLinkingTool(false);
    }
  };

  if (isEditing) {
    return (
      <div className="app-panel p-4 space-y-3">
        <div className="flex items-center justify-between">
          <h3 className="text-[13px] font-medium text-secondary">{t("mcp.editServer")}</h3>
          <button
            onClick={() => setIsEditing(false)}
            className="text-muted hover:text-secondary outline-none"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
        <div>
          <label className="text-[12px] text-muted mb-1 block">{t("mcp.serverName")}</label>
          <input
            type="text"
            value={editName}
            onChange={(e) => setEditName(e.target.value)}
            className="h-8 w-full rounded-[4px] border border-border-subtle bg-background px-2.5 text-[13px] text-secondary outline-none transition-colors focus:border-border"
          />
        </div>
        <div>
          <label className="text-[12px] text-muted mb-1 block">{t("mcp.description")}</label>
          <input
            type="text"
            value={editDescription}
            onChange={(e) => setEditDescription(e.target.value)}
            className="h-8 w-full rounded-[4px] border border-border-subtle bg-background px-2.5 text-[13px] text-secondary outline-none transition-colors focus:border-border"
          />
        </div>
        <div>
          <label className="text-[12px] text-muted mb-1 block">{t("mcp.configPath")}</label>
          <div className="flex gap-2">
            <input
              type="text"
              value={editConfigPath}
              onChange={(e) => setEditConfigPath(e.target.value)}
              className="h-8 min-w-0 flex-1 rounded-[4px] border border-border-subtle bg-background px-2.5 text-[13px] font-mono text-secondary outline-none transition-colors focus:border-border"
            />
            <button
              onClick={handleBrowseConfigPath}
              className="inline-flex h-8 items-center gap-1 rounded-[4px] border border-border-subtle px-2.5 text-[13px] text-muted transition-colors outline-none hover:text-secondary"
            >
              <FolderOpen className="w-3 h-3" />
            </button>
          </div>
        </div>
        <div className="flex justify-end gap-2">
          <button
            onClick={() => setIsEditing(false)}
            className="inline-flex h-8 items-center gap-1 rounded-[4px] border border-border-subtle px-2.5 text-[13px] text-muted transition-colors outline-none hover:text-secondary"
          >
            {t("common.cancel")}
          </button>
          <button
            onClick={handleSaveEdit}
            disabled={saving}
            className="inline-flex h-8 items-center gap-1 rounded-[4px] bg-accent px-2.5 text-[13px] text-white transition-colors outline-none hover:opacity-90 disabled:opacity-50"
          >
            {saving ? <Loader2 className="w-3 h-3 animate-spin" /> : <Check className="w-3 h-3" />}
            {t("common.save")}
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="app-panel p-4">
      <div className="flex items-start gap-3">
        <div className="mt-0.5 shrink-0">
          <button
            onClick={handleToggleActive}
            className="shrink-0 outline-none"
            title={server.is_active ? t("mcp.deactivate") : t("mcp.activate")}
          >
            {server.is_active ? (
              <CheckCircle2 className="h-4 w-4 text-emerald-500" />
            ) : (
              <Circle className="h-4 w-4 text-amber-500" />
            )}
          </button>
        </div>
        <div className="min-w-0 flex-1">
          <div className="flex items-start justify-between gap-2">
            <div className="min-w-0 flex-1">
              <div className="flex items-center gap-2">
                <Server className="h-4 w-4 text-muted shrink-0" />
                <h3 className="text-[13px] font-medium text-secondary truncate">{server.name}</h3>
                <span
                  className={cn(
                    "shrink-0 rounded-full px-2 py-0.5 text-[10px] font-medium",
                    server.is_active
                      ? "bg-emerald-500/10 text-emerald-600 dark:text-emerald-400"
                      : "bg-amber-500/10 text-amber-700 dark:text-amber-300"
                  )}
                >
                  {server.is_active ? t("mcp.active") : t("mcp.inactive")}
                </span>
              </div>
              {server.description && (
                <p className="mt-0.5 text-[12px] text-muted truncate">{server.description}</p>
              )}
            </div>
            <div className="flex items-center gap-0.5">
              <button
                onClick={() => {
                  setEditName(server.name);
                  setEditDescription(server.description || "");
                  setEditConfigPath(server.config_path);
                  setIsEditing(true);
                }}
                className="p-1 text-muted hover:text-accent outline-none"
                title={t("common.edit")}
              >
                <Pencil className="h-3 w-3" />
              </button>
              <button
                onClick={handleDelete}
                disabled={deleting}
                className="p-1 text-muted hover:text-red-500 outline-none disabled:opacity-50"
                title={t("common.delete")}
              >
                {deleting ? (
                  <Loader2 className="h-3 w-3 animate-spin" />
                ) : (
                  <Trash2 className="h-3 w-3" />
                )}
              </button>
            </div>
          </div>

          <p className="mt-1.5 text-[12px] font-mono text-muted truncate" title={server.config_path}>
            {compactHomePath(server.config_path)}
          </p>

          {linkedTools.length > 0 && (
            <div className="mt-3">
              <div className="flex items-center gap-1.5 mb-1.5">
                <LinkIcon className="h-3 w-3 text-muted" />
                <span className="text-[12px] font-medium text-muted">{t("mcp.linkedTools")}</span>
              </div>
              <div className="flex flex-wrap gap-1.5">
                {linkedTools.map((tool) => (
                  <div
                    key={tool.key}
                    className="group flex items-center gap-1 rounded-full bg-surface px-2 py-0.5 text-[11px] text-secondary"
                  >
                    <AgentIcon
                      agentKey={tool.key}
                      displayName={tool.display_name}
                      className="h-3.5 w-3.5"
                    />
                    <span className="max-w-[80px] truncate">{tool.display_name}</span>
                    <button
                      onClick={() => handleUnlinkTool(tool.key)}
                      className="ml-0.5 text-muted hover:text-red-500 outline-none opacity-0 group-hover:opacity-100 transition-opacity"
                    >
                      <X className="h-2.5 w-2.5" />
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="mt-3 flex flex-wrap items-center gap-2">
            <span className="text-[11px] text-muted">
              {t("mcp.linkedCount", { count: linkedTools.length })}
            </span>
            {tools.filter((t) => !linkedToolKeys.includes(t.key)).length > 0 && (
              <div className="relative group">
                <button className="text-[11px] text-accent hover:text-accent-light transition-colors outline-none">
                  + {t("mcp.linkTool")}
                </button>
                <div className="absolute left-0 top-full mt-1 z-10 hidden group-hover:block">
                  <div className="app-panel py-1 min-w-[160px] max-h-[200px] overflow-y-auto">
                    {tools
                      .filter((tool) => !linkedToolKeys.includes(tool.key))
                      .map((tool) => (
                        <button
                          key={tool.key}
                          onClick={() => handleLinkTool(tool.key)}
                          disabled={linkingTool}
                          className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[12px] text-secondary hover:bg-surface-hover transition-colors outline-none disabled:opacity-50"
                        >
                          <AgentIcon
                            agentKey={tool.key}
                            displayName={tool.display_name}
                            className="h-4 w-4"
                          />
                          <span className="truncate">{tool.display_name}</span>
                        </button>
                      ))}
                  </div>
                </div>
              </div>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
