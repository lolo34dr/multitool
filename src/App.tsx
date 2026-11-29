import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { version as packageVersion } from "../package.json";
import {
  Archive,
  ArrowDownToLine,
  ArrowRight,
  Check,
  ChevronDown,
  CircleHelp,
  FileImage,
  FileText,
  Film,
  FolderOpen,
  LoaderCircle,
  LockKeyhole,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  WandSparkles,
  X,
} from "lucide-react";
import type { ConversionResult, FileInfo, UpdateNotice } from "./types";

type ToolCategory = "all" | "image" | "video" | "document" | "archive";

const releaseUrl = "https://github.com/lolo34dr/multitool/releases/latest";

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  const units = ["KB", "MB", "GB", "TB"];
  let value = bytes / 1024;
  let unit = units[0];
  for (let index = 0; value >= 1024 && index < units.length - 1; index += 1) {
    value /= 1024;
    unit = units[index + 1];
  }
  return `${value.toFixed(value >= 10 ? 0 : 1)} ${unit}`;
}

function getErrorMessage(cause: unknown, fallback: string): string {
  if (typeof cause === "string" && cause.trim()) return cause;
  if (cause instanceof Error && cause.message.trim()) return cause.message;
  if (cause && typeof cause === "object" && "message" in cause) {
    const message = cause.message;
    if (typeof message === "string" && message.trim()) return message;
  }
  return fallback;
}

function categoryLabel(category: string): string {
  const labels: Record<string, string> = {
    image: "Image",
    video: "Video & audio",
    document: "Document",
    archive: "Archive",
    unsupported: "Other file",
  };
  return labels[category] ?? "File";
}

function App() {
  const [fileInfo, setFileInfo] = useState<FileInfo | null>(null);
  const [outputFormat, setOutputFormat] = useState("");
  const [outputDirectory, setOutputDirectory] = useState("");
  const [converting, setConverting] = useState(false);
  const [error, setError] = useState("");
  const [result, setResult] = useState<ConversionResult | null>(null);
  const [version, setVersion] = useState(packageVersion);
  const [update, setUpdate] = useState<Update | null>(null);
  const [updateNotice, setUpdateNotice] = useState<UpdateNotice | null>(null);
  const [updateBusy, setUpdateBusy] = useState(false);
  const [updateConfigured, setUpdateConfigured] = useState(false);
  const [updaterSupported, setUpdaterSupported] = useState(false);
  const [portableBuild, setPortableBuild] = useState(false);
  const [activeCategory, setActiveCategory] = useState<ToolCategory>("all");
  const [showSettings, setShowSettings] = useState(false);
  const [copiedPath, setCopiedPath] = useState(false);
  const checkedForUpdates = useRef(false);

  const outputOptions = useMemo(() => fileInfo?.formats ?? [], [fileInfo]);
  const toolSectionTitle: Record<ToolCategory, string> = {
    all: "A tool for every file",
    image: "Image tools",
    video: "Video & audio tools",
    document: "Document tools",
    archive: "Archive tools",
  };

  function showToolCategory(category: Exclude<ToolCategory, "all">) {
    return activeCategory === "all" || activeCategory === category;
  }

  useEffect(() => {
    void loadAppState();
  }, []);

  async function loadAppState() {
    try {
      const [appVersion, configured, portable, autoUpdatesSupported] = await Promise.all([
        invoke<string>("get_app_version"),
        invoke<boolean>("updater_is_configured"),
        invoke<boolean>("is_portable_build"),
        invoke<boolean>("auto_updates_supported"),
      ]);
      setVersion(appVersion);
      setUpdateConfigured(configured);
      setPortableBuild(portable);
      setUpdaterSupported(autoUpdatesSupported);
      if (configured && (autoUpdatesSupported || portable) && !checkedForUpdates.current) {
        checkedForUpdates.current = true;
        await checkForUpdates(portable, configured, autoUpdatesSupported, appVersion);
      }
    } catch {
      // The page can also be opened in a regular browser during UI development.
    }
  }

  async function checkForUpdates(
    isPortable = portableBuild,
    configured = updateConfigured,
    supported = updaterSupported,
    currentVersion = version,
  ) {
    if (!configured) {
      setError("Automatic updates are not configured yet. See the release setup in the README.");
      return;
    }
    if (!supported && !isPortable) {
      setError("Updates for this package are managed by your Linux package manager.");
      return;
    }
    setUpdateBusy(true);
    setError("");
    try {
      const availableUpdate = await check();
      if (!availableUpdate) {
        setUpdate(null);
        setUpdateNotice({ version: currentVersion, body: "You are using the latest version." });
        return;
      }
      if (isPortable) {
        setUpdate(null);
        setUpdateNotice({
          version: availableUpdate.version,
          body: "A new version is available. Download the latest portable release and replace this folder.",
        });
      } else {
        setUpdate(availableUpdate);
        setUpdateNotice({
          version: availableUpdate.version,
          body: "A signed update is ready to install.",
        });
      }
    } catch (cause) {
      const message = getErrorMessage(cause, "The update check failed.");
      setError(`Could not check for updates: ${message}`);
    } finally {
      setUpdateBusy(false);
    }
  }

  async function chooseFile() {
    setError("");
    setResult(null);
    const selection = await open({ multiple: false, directory: false });
    if (typeof selection !== "string") return;
    await inspectFile(selection);
  }

  async function inspectFile(path: string) {
    setError("");
    setResult(null);
    try {
      const info = await invoke<FileInfo>("inspect_file", { inputPath: path });
      setFileInfo(info);
      setOutputFormat(info.formats[0]?.value ?? "");
      setOutputDirectory("");
    } catch (cause) {
      setFileInfo(null);
      setError(getErrorMessage(cause, "This file could not be opened."));
    }
  }

  async function chooseOutputDirectory() {
    const selection = await open({ multiple: false, directory: true });
    if (typeof selection === "string") setOutputDirectory(selection);
  }

  async function convertFile() {
    if (!fileInfo || !outputDirectory || !outputFormat) return;
    setConverting(true);
    setError("");
    setResult(null);
    try {
      const conversion = await invoke<ConversionResult>("convert_file", {
        inputPath: fileInfo.filePath,
        outputDirectory,
        outputFormat,
      });
      setResult(conversion);
    } catch (cause) {
      setError(getErrorMessage(cause, "The conversion failed."));
    } finally {
      setConverting(false);
    }
  }

  async function copyOutputPath() {
    if (!result) return;
    await navigator.clipboard.writeText(result.outputPath);
    setCopiedPath(true);
    window.setTimeout(() => setCopiedPath(false), 1600);
  }

  async function installUpdate() {
    if (!update) return;
    setUpdateBusy(true);
    setError("");
    try {
      await update.downloadAndInstall();
      await relaunch();
    } catch (cause) {
      const message = getErrorMessage(cause, "The update could not be installed.");
      setError(`Could not install the update: ${message}`);
    } finally {
      setUpdateBusy(false);
    }
  }

  async function openLatestRelease() {
    try {
      await openUrl(releaseUrl);
    } catch {
      setError(`Open this address in your browser: ${releaseUrl}`);
    }
  }

  const canConvert = Boolean(
    fileInfo?.converterAvailable && outputDirectory && outputFormat && !converting,
  );

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand-lockup">
          <div className="brand-mark"><Sparkles size={19} strokeWidth={2.3} /></div>
          <div>
            <span className="brand-name">MultiTool</span>
            <span className="brand-caption">FILE WORKSPACE</span>
          </div>
        </div>

        <div className="sidebar-section-label">WORKSPACE</div>
        <nav className="category-nav" aria-label="Conversion categories">
          <button className={`nav-item ${activeCategory === "all" ? "active" : ""}`} onClick={() => setActiveCategory("all")}>
            <WandSparkles size={17} /> <span>All tools</span>
          </button>
          <button className={`nav-item ${activeCategory === "image" ? "active" : ""}`} onClick={() => setActiveCategory("image")}>
            <FileImage size={17} /> <span>Images</span>
          </button>
          <button className={`nav-item ${activeCategory === "video" ? "active" : ""}`} onClick={() => setActiveCategory("video")}>
            <Film size={17} /> <span>Video & audio</span>
          </button>
          <button className={`nav-item ${activeCategory === "document" ? "active" : ""}`} onClick={() => setActiveCategory("document")}>
            <FileText size={17} /> <span>Documents</span>
          </button>
          <button className={`nav-item ${activeCategory === "archive" ? "active" : ""}`} onClick={() => setActiveCategory("archive")}>
            <Archive size={17} /> <span>Archives</span>
          </button>
        </nav>

        <div className="sidebar-bottom">
          <div className="privacy-card">
            <div className="privacy-icon"><LockKeyhole size={16} /></div>
            <div>
              <strong>Your files stay yours</strong>
              <span>Files are processed on this device.</span>
            </div>
          </div>
          <button className="settings-link" onClick={() => setShowSettings(true)}>
            <CircleHelp size={16} /> <span>Help & updates</span>
          </button>
          <div className="sidebar-version">Version {version}</div>
        </div>
      </aside>

      <main className="main-content">
        <header className="topbar">
          <div className="breadcrumb"><span>Workspace</span><ChevronDown size={14} /><strong>Convert files</strong></div>
          <div className="topbar-right">
            <div className="local-badge"><span className="status-dot" /> Local processing</div>
            <button className="avatar-button" aria-label="Open help and updates" onClick={() => setShowSettings(true)}>M</button>
          </div>
        </header>

        <div className="content-wrap">
          <section className="hero-row">
            <div>
              <div className="eyebrow"><span className="eyebrow-line" /> YOUR FILE TOOLKIT</div>
              <h1>Make any file<br /><span>work for you.</span></h1>
              <p className="hero-copy">Convert images, video, audio, documents, and archives in one focused workspace.</p>
            </div>
            <div className="hero-orbit" aria-hidden="true">
              <div className="orbit-ring orbit-ring-outer" />
              <div className="orbit-ring orbit-ring-inner" />
              <div className="orbit-center"><Sparkles size={27} /></div>
              <div className="orbit-chip chip-image"><FileImage size={17} /></div>
              <div className="orbit-chip chip-video"><Film size={17} /></div>
              <div className="orbit-chip chip-doc"><FileText size={17} /></div>
            </div>
          </section>

          <section className="converter-card">
            <div className="card-heading">
              <div>
                <div className="section-kicker">QUICK CONVERTER</div>
                <h2>Start with a file</h2>
                <p>Choose an input and MultiTool will show compatible output formats.</p>
              </div>
              <div className="secure-badge"><ShieldCheck size={15} /> Private by design</div>
            </div>

            <button className={`file-picker ${fileInfo ? "has-file" : ""}`} onClick={() => void chooseFile()}>
              <div className="picker-icon"><FolderOpen size={22} /></div>
              <div className="picker-copy">
                {fileInfo ? (
                  <>
                    <strong>{fileInfo.fileName}</strong>
                    <span>{formatBytes(fileInfo.sizeBytes)} <span className="inline-separator">·</span> {categoryLabel(fileInfo.category)}</span>
                  </>
                ) : (
                  <>
                    <strong>Choose a file to convert</strong>
                    <span>Images, videos, audio, documents, or archives</span>
                  </>
                )}
              </div>
              {fileInfo ? <span className="change-file">Change file</span> : <ArrowRight size={18} className="picker-arrow" />}
            </button>

            {fileInfo && (
              <div className="conversion-controls">
                <div className="control-group">
                  <label htmlFor="format-select">Convert to</label>
                  <div className="select-wrap">
                    <select id="format-select" value={outputFormat} onChange={(event) => setOutputFormat(event.target.value)} disabled={outputOptions.length === 0}>
                      {outputOptions.length === 0 && <option value="">No compatible formats</option>}
                      {outputOptions.map((option) => <option key={option.value} value={option.value}>{option.label}</option>)}
                    </select>
                    <ChevronDown size={16} />
                  </div>
                </div>
                <div className="control-group destination-group">
                  <label>Save to</label>
                  <button className="destination-button" onClick={() => void chooseOutputDirectory()}>
                    <FolderOpen size={16} />
                    <span>{outputDirectory || "Choose a destination folder"}</span>
                    <ChevronDown size={15} />
                  </button>
                </div>
                <button className="convert-button" disabled={!canConvert} onClick={() => void convertFile()}>
                  {converting ? <LoaderCircle size={17} className="spin" /> : <Sparkles size={17} />}
                  <span>{converting ? "Converting…" : "Convert file"}</span>
                  {!converting && <ArrowRight size={16} />}
                </button>
              </div>
            )}

            {fileInfo && fileInfo.capabilityMessage && (
              <div className="notice notice-neutral"><CircleHelp size={16} /><span>{fileInfo.capabilityMessage}</span></div>
            )}
            {error && <div className="notice notice-error"><X size={16} /><span>{error}</span></div>}
            {result && (
              <div className="result-card">
                <div className="result-check"><Check size={17} /></div>
                <div className="result-copy">
                  <strong>Conversion complete</strong>
                  <span>{result.outputPath} <i>·</i> {formatBytes(result.bytesWritten)}</span>
                </div>
                <button className="result-action" onClick={() => void copyOutputPath()}>
                  {copiedPath ? <Check size={15} /> : <ArrowDownToLine size={15} />}
                  {copiedPath ? "Copied" : "Copy path"}
                </button>
              </div>
            )}
          </section>

          <section className="tools-section">
            <div className="tools-heading">
              <div>
                <div className="section-kicker">BUILT FOR EVERYDAY WORK</div>
                <h2>{toolSectionTitle[activeCategory]}</h2>
              </div>
              <span className="tools-caption">Fast, focused, and easy to use</span>
            </div>
            <div className="tool-grid">
              {showToolCategory("image") && <button className={`tool-card ${activeCategory === "image" ? "tool-card-selected" : ""}`} onClick={() => setActiveCategory("image")}>
                <div className="tool-icon tool-icon-purple"><FileImage size={19} /></div>
                <div><strong>Image converter</strong><span>PNG, JPG, WebP, GIF & more</span></div>
                <ArrowRight size={16} className="tool-arrow" />
              </button>}
              {showToolCategory("video") && <button className={`tool-card ${activeCategory === "video" ? "tool-card-selected" : ""}`} onClick={() => setActiveCategory("video")}>
                <div className="tool-icon tool-icon-blue"><Film size={19} /></div>
                <div><strong>Video & audio</strong><span>MP4, WebM, MP3, WAV & more</span></div>
                <ArrowRight size={16} className="tool-arrow" />
              </button>}
              {showToolCategory("document") && <button className={`tool-card ${activeCategory === "document" ? "tool-card-selected" : ""}`} onClick={() => setActiveCategory("document")}>
                <div className="tool-icon tool-icon-orange"><FileText size={19} /></div>
                <div><strong>Document converter</strong><span>PDF, DOCX, ODT, TXT & more</span></div>
                <ArrowRight size={16} className="tool-arrow" />
              </button>}
              {showToolCategory("archive") && <button className={`tool-card ${activeCategory === "archive" ? "tool-card-selected" : ""}`} onClick={() => setActiveCategory("archive")}>
                <div className="tool-icon tool-icon-green"><Archive size={19} /></div>
                <div><strong>Archive tools</strong><span>Create and extract ZIP & TAR.GZ files</span></div>
                <ArrowRight size={16} className="tool-arrow" />
              </button>}
            </div>
          </section>

          <footer className="app-footer">
            <span><LockKeyhole size={13} /> Your files never leave your device.</span>
            <button onClick={() => setShowSettings(true)}>About MultiTool <ArrowRight size={13} /></button>
          </footer>
        </div>
      </main>

      {updateNotice && (
        <div className="update-toast" role="status">
          <div className="update-toast-icon"><RefreshCw size={17} /></div>
          <div className="update-toast-copy"><strong>{updateNotice.version === version ? "Up to date" : `Version ${updateNotice.version} is ready`}</strong><span>{updateNotice.body}</span></div>
          {update && !portableBuild ? <button onClick={() => void installUpdate()} disabled={updateBusy}>{updateBusy ? "Installing…" : "Install"}</button> : updateNotice.version !== version && portableBuild ? <button onClick={() => void openLatestRelease()}>View release</button> : null}
          <button className="toast-close" aria-label="Dismiss" onClick={() => { setUpdateNotice(null); setUpdate(null); }}><X size={15} /></button>
        </div>
      )}

      {showSettings && (
        <div className="modal-backdrop" onMouseDown={(event) => { if (event.target === event.currentTarget) setShowSettings(false); }}>
          <section className="settings-modal" role="dialog" aria-modal="true" aria-labelledby="settings-title">
            <div className="modal-heading">
              <div className="tool-icon tool-icon-purple"><Sparkles size={18} /></div>
              <button className="modal-close" onClick={() => setShowSettings(false)} aria-label="Close"><X size={18} /></button>
            </div>
            <div className="section-kicker">ABOUT THIS WORKSPACE</div>
            <h2 id="settings-title">MultiTool</h2>
            <p className="modal-copy">A local-first desktop workspace for common file conversions.</p>
            <div className="settings-row"><span>Application version</span><strong>{version}</strong></div>
            <div className="settings-row"><span>Update service</span><strong className={updateConfigured ? "text-success" : "text-muted"}>{updateConfigured ? "Configured" : "Setup required"}</strong></div>
            <div className="settings-row"><span>Distribution</span><strong>{portableBuild ? "Portable" : "Installed"}</strong></div>
            {!updateConfigured && <p className="settings-hint">Signed updates become available after the release signing key is configured. See the release guide in the README.</p>}
            {updateConfigured && !updaterSupported && !portableBuild && <p className="settings-hint">Updates for this Linux package are managed by your distribution. The AppImage release supports in-app updates.</p>}
            <div className="modal-actions">
              <button className="secondary-button" onClick={() => void checkForUpdates()} disabled={updateBusy || (!updaterSupported && !portableBuild)}><RefreshCw size={15} className={updateBusy ? "spin" : ""} /> Check for updates</button>
              <button className="text-button" onClick={() => void openLatestRelease()}>Release page <ArrowRight size={14} /></button>
            </div>
          </section>
        </div>
      )}
    </div>
  );
}

export default App;
