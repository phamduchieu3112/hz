//! Serialize extension discovery and mutations independently of chat traffic.
use super::*;
use crate::extension_manifest::{ExtensionPermission, ExtensionRegistry, ExtensionStateStore};
use crate::extension_store::{self, StoreEntry, StoreIndex};
use crate::theme_plugin::{ThemePluginManifest, ThemeRegistry};

/// Jobs are processed in order so that a stale scan cannot undo a consent change.
pub enum PluginJob {
    Reload(bool),
    Export(Box<ThemePluginManifest>),
    ExportLegacy,
    OpenThemes,
    OpenExtensions,
    FetchStore,
    Install(Box<StoreEntry>),
    Enable(String, Vec<ExtensionPermission>),
    Disable(String),
    Remove(String),
}

/// Immutable snapshots returned to the renderer after the disk operation completes.
pub enum PluginUpdate {
    Catalog(ThemeRegistry, ExtensionRegistry, Option<String>, String),
    Store(StoreIndex),
    Opened,
}

/// Carry the account selected when the user issued the command, even across a delayed download.
pub struct PluginRequest {
    pub account: String,
    pub epoch: u64,
    pub job: PluginJob,
}

impl ZaloGuiApp {
    pub(super) fn reset_account_plugins(&mut self) {
        if let Some(host) = &mut self.extension_host {
            let (tx, rx) = channel();
            host.rotate_account(tx);
            self.extension_events_rx = rx;
        }
        self.extension_active_tab = None;
        self.extension_consent_pending = None;
        self.extension_store_loading = false;
        self.extension_registry = ExtensionRegistry::default();
        self.extension_statuses.clear();
        self.extension_ui_trees.clear();
        self.extension_fields.clear();
        self.extension_tab_badges.clear();
        self.theme_registry = ThemeRegistry::load_from_dirs(&[]);
        self.theme_dirty = true;
        self.queue_plugin(PluginJob::Reload(false));
    }

    pub(super) fn queue_plugin(&mut self, job: PluginJob) {
        if WORKER_TX.get().is_none_or(|tx| {
            tx.send(WorkerCmd::Plugin(PluginRequest {
                account: self.user_uin.clone(),
                epoch: self.active_account_epoch,
                job,
            }))
            .is_err()
        }) {
            self.extension_store_loading = false;
            self.show_toast("Không thể kết nối với tác vụ quản lý tiện ích");
        }
    }
}

/// Keep plugin traffic bounded and separate from the session command loop.
pub(super) fn start(tx: GuiTx) -> tokio::sync::mpsc::Sender<PluginRequest> {
    let (jobs, mut receiver) = tokio::sync::mpsc::channel::<PluginRequest>(16);
    tokio::spawn(async move {
        while let Some(PluginRequest {
            account,
            epoch,
            job,
        }) = receiver.recv().await
        {
            let result = execute(account, job).await;
            if tx.send(GuiEvent::PluginFinished(epoch, result)).is_err() {
                break;
            }
        }
    });
    jobs
}

async fn execute(account: String, job: PluginJob) -> Result<PluginUpdate, String> {
    if !crate::account_manager::is_safe_uin(&account) && !matches!(job, PluginJob::Reload(_)) {
        return Err("Hãy đăng nhập để quản lý tiện ích".into());
    }
    let archive = match &job {
        PluginJob::FetchStore => {
            let client = extension_store::build_cookieless_store_client()?;
            return extension_store::fetch_store_index(
                &client,
                extension_store::DEFAULT_STORE_REGISTRY_URL,
            )
            .await
            .map(PluginUpdate::Store);
        }
        PluginJob::Install(entry) => {
            let client = extension_store::build_cookieless_store_client()?;
            extension_store::fetch_bounded_store_bytes(
                &client,
                &entry.download_url,
                extension_store::MAX_EXTENSION_ARCHIVE_BYTES,
            )
            .await?
        }
        _ => Vec::new(),
    };
    tokio::task::spawn_blocking(move || apply(&account, job, &archive))
        .await
        .map_err(|_| "Tác vụ quản lý tiện ích bị gián đoạn".to_string())?
}

fn apply(account: &str, job: PluginJob, archive: &[u8]) -> Result<PluginUpdate, String> {
    let themes = crate::data_dir::plugin_theme_dir();
    let legacy = || std::fs::read_to_string("theme.json").ok();
    if !crate::account_manager::is_safe_uin(account) {
        return Ok(PluginUpdate::Catalog(
            ThemeRegistry::load_from_dirs(&[&themes]),
            ExtensionRegistry::default(),
            legacy(),
            String::new(),
        ));
    }
    let extensions = crate::data_dir::plugin_extension_dir().join(account);
    std::fs::create_dir_all(&extensions)
        .map_err(|e| format!("Không tạo được thư mục tiện ích: {e}"))?;
    let path = extensions.join("extensions_state.json");
    let mut state = ExtensionStateStore::load(&path);
    let before = state.clone();
    let mut message = String::new();
    let mut report_count = false;
    match job {
        PluginJob::Reload(report) => {
            crate::data_dir::ensure_plugin_dirs();
            report_count = report;
        }
        PluginJob::OpenThemes | PluginJob::OpenExtensions => {
            let dir = if matches!(job, PluginJob::OpenThemes) {
                themes
            } else {
                extensions
            };
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let absolute = std::fs::canonicalize(dir).map_err(|e| e.to_string())?;
            open_external_url(&absolute.to_string_lossy())?;
            return Ok(PluginUpdate::Opened);
        }
        PluginJob::ExportLegacy => {
            ThemePalette::export_template("theme.json")
                .map_err(|e| format!("Lỗi xuất theme.json: {e}"))?;
            message = "Đã xuất mẫu theme.json tại thư mục ứng dụng".into();
        }
        PluginJob::Export(base) => {
            let out =
                ThemeRegistry::export_template(&themes, &base, "my-custom-theme", "Chủ đề của tôi")
                    .map_err(|e| format!("Không thể xuất chủ đề mẫu: {e}"))?;
            message = format!("Đã xuất chủ đề mẫu tại {}", out.display());
        }
        PluginJob::Install(entry) => {
            // A replacement executable always needs fresh approval, even with identical permissions.
            if entry.tier == crate::extension_manifest::ExtensionTier::Sidecar {
                state.disable(&entry.id);
                state
                    .save(&path)
                    .map_err(|e| format!("Không lưu được quyền tiện ích: {e}"))?;
            }
            extension_store::install_extension_archive(&extensions, &entry, archive)?;
            message = format!("Đã cài tiện ích {}", entry.name);
        }
        PluginJob::Remove(id) => {
            extension_store::uninstall_extension(&extensions, &id)?;
            state.entries.remove(&id);
            message = format!("Đã gỡ tiện ích {id}");
        }
        PluginJob::Enable(id, permissions) => state.grant_and_enable(&id, &permissions),
        PluginJob::Disable(id) => state.disable(&id),
        PluginJob::FetchStore => return Err("Yêu cầu kho tiện ích không hợp lệ".into()),
    }
    let registry = ExtensionRegistry::discover(&extensions, &themes, &mut state);
    let themes = ThemeRegistry::load_from_dirs(&[&themes, &extensions]);
    if before != state {
        state
            .save(&path)
            .map_err(|e| format!("Không lưu được quyền tiện ích: {e}"))?;
    }
    if report_count {
        message = format!(
            "Đã tải {} chủ đề và {} tiện ích",
            themes.plugins.len(),
            registry.extensions.len()
        );
    }
    Ok(PluginUpdate::Catalog(themes, registry, legacy(), message))
}
