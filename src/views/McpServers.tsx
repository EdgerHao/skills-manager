import { useState, useEffect, useCallback } from "react";
import {
  Server,
  Plus,
  RefreshCw,
  Loader2,
  X,
  FolderOpen,
  Check,
  Search,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { open as dialogOpen } from "@tauri-apps/plugin-dialog";
import { cn } from "../utils";
import { useApp } from "../context/AppContext";
import { McpServerCard } from "../components/McpServerCard";
import * as api from "../lib/tauri";
import type { McpServer } from "../lib/tauri";

export function McpServers() {
  const { t } = useTranslation();
  const { tools, refreshTools } = useApp();
  const [servers, setServers] = useState<McpServer[]>([]);
  const [loading, setLoading] = useState(true);
  const [syncing, setSyncing] = useState(false);
  const [scanning, setScanning] = useState(false);
  const [showAdd, setShowAdd] = useState(false);
  const [addName, setAddName] = useState("");
  const [addDescription, setAddDescription] = useState("");
  const [addConfigPath, setAddConfigPath] = useState("");
  const [adding, setAdding] = useState(false);
  const [searchQuery, setSearchQuery] = useState("");

  const loadServers = useCallback(async () => {
    setLoading(true);
    try {
      const data = await api.getMcpServers();
      setServers(data);
    } catch (e) {
      toast.error(String(e));
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadServers();
  }, [loadServers]);

  const handleSyncConfig = async () => {
    setSyncing(true);
    try {
      const result = await api.syncMcpConfigWithResult();
      toast.success(
        t("mcp.syncComplete", {
          added: result.added,
          updated: result.updated,
          removed: result.removed,
        })
      );
      await loadServers();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setSyncing(false);
    }
  };

  const handleScanServers = async () => {
    setScanning(true);
    try {
      const found = await api.scanExistingMcpServers();
      if (found.length === 0) {
        toast.info(t("mcp.noServersFound"));
      } else {
        toast.success(t("mcp.serversFound", { count: found.length }));
        await loadServers();
      }
    } catch (e) {
      toast.error(String(e));
    } finally {
      setScanning(false);
    }
  };

  const handleBrowseConfigPath = async () => {
    const selected = await dialogOpen({
      filters: [{ name: "JSON", extensions: ["json"] }],
      multiple: false,
    });
    if (selected && typeof selected === "string") {
      setAddConfigPath(selected);
    }
  };

  const handleAddServer = async () => {
    if (!addName.trim() || !addConfigPath.trim()) {
      toast.error(t("mcp.nameAndPathRequired"));
      return;
    }
    setAdding(true);
    try {
      await api.createMcpServer(
        addName.trim(),
        addDescription.trim() || null,
        addConfigPath.trim()
      );
      toast.success(t("mcp.serverCreated"));
      setShowAdd(false);
      setAddName("");
      setAddDescription("");
      setAddConfigPath("");
      await loadServers();
    } catch (e) {
      toast.error(String(e));
    } finally {
      setAdding(false);
    }
  };

  const filteredServers = servers.filter(
    (server) =>
      server.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      (server.description?.toLowerCase().includes(searchQuery.toLowerCase()) ?? false)
  );

  const installedTools = tools.filter((tool) => tool.installed && tool.enabled);

  return (
    <div className="app-page">
      <div className="app-page-header">
        <div className="flex items-center gap-2">
          <Server className="w-4 h-4 text-accent" />
          <h1 className="app-page-title">{t("mcp.title")}</h1>
        </div>
        <div className="flex items-center gap-2">
          <button
            onClick={handleScanServers}
            disabled={scanning}
            className="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border-subtle px-2.5 text-[13px] text-muted transition-colors outline-none hover:text-secondary disabled:opacity-50"
          >
            {scanning ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Search className="w-3.5 h-3.5" />}
            {t("mcp.scanServers")}
          </button>
          <button
            onClick={handleSyncConfig}
            disabled={syncing}
            className="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border-subtle px-2.5 text-[13px] text-muted transition-colors outline-none hover:text-secondary disabled:opacity-50"
          >
            {syncing ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <RefreshCw className="w-3.5 h-3.5" />}
            {t("mcp.syncConfig")}
          </button>
          <button
            onClick={() => setShowAdd(true)}
            className="inline-flex h-8 items-center gap-1.5 rounded-[4px] bg-accent px-2.5 text-[13px] text-white transition-colors outline-none hover:opacity-90"
          >
            <Plus className="w-3.5 h-3.5" />
            {t("mcp.addServer")}
          </button>
        </div>
      </div>

      {loading ? (
        <div className="flex items-center justify-center py-12">
          <Loader2 className="w-6 h-6 animate-spin text-muted" />
        </div>
      ) : servers.length === 0 ? (
        <div className="flex flex-col items-center justify-center py-12 text-center">
          <Server className="w-12 h-12 text-faint mb-4" />
          <h2 className="text-[15px] font-medium text-secondary mb-2">{t("mcp.noServers")}</h2>
          <p className="text-[13px] text-muted mb-4 max-w-md">{t("mcp.noServersDesc")}</p>
          <div className="flex items-center gap-2">
            <button
              onClick={handleScanServers}
              disabled={scanning}
              className="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border-subtle px-2.5 text-[13px] text-muted transition-colors outline-none hover:text-secondary"
            >
              {scanning ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Search className="w-3.5 h-3.5" />}
              {t("mcp.scanServers")}
            </button>
            <button
              onClick={() => setShowAdd(true)}
              className="inline-flex h-8 items-center gap-1.5 rounded-[4px] bg-accent px-2.5 text-[13px] text-white transition-colors outline-none hover:opacity-90"
            >
              <Plus className="w-3.5 h-3.5" />
              {t("mcp.addServer")}
            </button>
          </div>
        </div>
      ) : (
        <>
          <div className="mb-4 flex items-center gap-2">
            <div className="relative flex-1 max-w-xs">
              <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 w-3.5 h-3.5 text-muted" />
              <input
                type="text"
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder={t("mcp.searchPlaceholder")}
                className="h-8 w-full rounded-[4px] border border-border-subtle bg-background pl-8 pr-2.5 text-[13px] text-secondary outline-none transition-colors focus:border-border"
              />
            </div>
            <span className="text-[13px] text-muted">
              {filteredServers.length} / {servers.length}
            </span>
          </div>

          <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
            {filteredServers.map((server) => (
              <McpServerCard
                key={server.id}
                server={server}
                tools={installedTools}
                onUpdate={loadServers}
              />
            ))}
          </div>
        </>
      )}

      {showAdd && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
          <div className="app-panel w-full max-w-md p-4 space-y-4">
            <div className="flex items-center justify-between">
              <h3 className="text-[14px] font-medium text-secondary">{t("mcp.addServer")}</h3>
              <button
                onClick={() => {
                  setShowAdd(false);
                  setAddName("");
                  setAddDescription("");
                  setAddConfigPath("");
                }}
                className="text-muted hover:text-secondary outline-none"
              >
                <X className="w-4 h-4" />
              </button>
            </div>

            <div>
              <label className="text-[12px] text-muted mb-1 block">
                {t("mcp.serverName")} <span className="text-red-500">*</span>
              </label>
              <input
                type="text"
                value={addName}
                onChange={(e) => setAddName(e.target.value)}
                placeholder={t("mcp.serverNamePlaceholder")}
                className="h-9 w-full rounded-[4px] border border-border-subtle bg-background px-2.5 text-[13px] text-secondary outline-none transition-colors focus:border-border"
              />
            </div>

            <div>
              <label className="text-[12px] text-muted mb-1 block">{t("mcp.description")}</label>
              <input
                type="text"
                value={addDescription}
                onChange={(e) => setAddDescription(e.target.value)}
                placeholder={t("mcp.descriptionPlaceholder")}
                className="h-9 w-full rounded-[4px] border border-border-subtle bg-background px-2.5 text-[13px] text-secondary outline-none transition-colors focus:border-border"
              />
            </div>

            <div>
              <label className="text-[12px] text-muted mb-1 block">
                {t("mcp.configPath")} <span className="text-red-500">*</span>
              </label>
              <div className="flex gap-2">
                <input
                  type="text"
                  value={addConfigPath}
                  onChange={(e) => setAddConfigPath(e.target.value)}
                  placeholder={t("mcp.configPathPlaceholder")}
                  className="h-9 min-w-0 flex-1 rounded-[4px] border border-border-subtle bg-background px-2.5 text-[13px] font-mono text-secondary outline-none transition-colors focus:border-border"
                />
                <button
                  onClick={handleBrowseConfigPath}
                  className="inline-flex h-9 items-center gap-1 rounded-[4px] border border-border-subtle px-2.5 text-[13px] text-muted transition-colors outline-none hover:text-secondary"
                >
                  <FolderOpen className="w-3.5 h-3.5" />
                </button>
              </div>
              <p className="mt-1 text-[11px] text-muted">{t("mcp.configPathHint")}</p>
            </div>

            <div className="flex justify-end gap-2 pt-2">
              <button
                onClick={() => {
                  setShowAdd(false);
                  setAddName("");
                  setAddDescription("");
                  setAddConfigPath("");
                }}
                className="inline-flex h-8 items-center gap-1 rounded-[4px] border border-border-subtle px-3 text-[13px] text-muted transition-colors outline-none hover:text-secondary"
              >
                {t("common.cancel")}
              </button>
              <button
                onClick={handleAddServer}
                disabled={adding || !addName.trim() || !addConfigPath.trim()}
                className="inline-flex h-8 items-center gap-1 rounded-[4px] bg-accent px-3 text-[13px] text-white transition-colors outline-none hover:opacity-90 disabled:opacity-50"
              >
                {adding ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Plus className="w-3.5 h-3.5" />}
                {t("mcp.createServer")}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
