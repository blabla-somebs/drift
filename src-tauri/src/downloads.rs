use serde::Serialize;
use std::{collections::VecDeque, sync::{Arc, Mutex}};
use tauri::{State, Webview};

const MAX_RECENT: usize = 100;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    InProgress,
    Completed,
    Interrupted,
}

#[derive(Debug, Clone, Serialize)]
pub struct DownloadItem {
    id: u64,
    name: String,
    state: Status,
    received_bytes: u64,
    total_bytes: Option<u64>,
}

#[derive(Default)]
struct DownloadLog {
    next_id: u64,
    items: VecDeque<DownloadItem>,
}

#[derive(Default, Clone)]
pub struct Downloads(Arc<Mutex<DownloadLog>>);

impl DownloadLog {
    #[cfg(windows)]
    fn start(&mut self, name: String, received_bytes: u64, total_bytes: Option<u64>) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        if self.items.len() == MAX_RECENT {
            let oldest_finished = self.items.iter().rposition(|item| item.state != Status::InProgress);
            self.items.remove(oldest_finished.unwrap_or(MAX_RECENT - 1));
        }
        self.items.push_front(DownloadItem {
            id, name, state: Status::InProgress, received_bytes, total_bytes,
        });
        id
    }
}

/// Session-only metadata, newest first. Full paths and URLs never leave Rust.
#[tauri::command]
pub fn downloads_list(caller: Webview, downloads: State<'_, Downloads>) -> Result<Vec<DownloadItem>, String> {
    crate::caller_ok(&caller)?;
    let log = downloads.0.lock().map_err(|_| "Downloads list is unavailable.")?;
    Ok(log.items.iter().cloned().collect())
}

#[cfg(windows)]
pub fn watch_downloads(page: &Webview) -> tauri::Result<()> {
    use tauri::Manager;
    use tauri_plugin_dialog::DialogExt;
    use webview2_com::{
        BytesReceivedChangedEventHandler, DownloadStartingEventHandler, StateChangedEventHandler,
        Microsoft::Web::WebView2::Win32::*,
    };
    use windows_core::Interface;

    let downloads = page.state::<Downloads>().inner().clone();
    let app = page.app_handle().clone();
    let parent = page.window();
    page.with_webview(move |platform| unsafe {
        let Ok(core) = platform.controller().CoreWebView2() else { return; };
        let Ok(core) = core.cast::<ICoreWebView2_4>() else { return; };
        let starting = DownloadStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else { return Ok(()); };
            let operation = args.DownloadOperation()?;

            // WebView2 still performs the transfer and all engine safety checks.
            // The only customization is requiring a destination from a native dialog.
            let mut path = Default::default();
            let _ = args.ResultFilePath(&mut path);
            let default_path = std::path::PathBuf::from(webview2_com::take_pwstr(path));
            let name = filename(&default_path.to_string_lossy())
                .unwrap_or_else(|| "Download".into());
            let (received, total) = counters(&operation);
            let id = match downloads.0.lock() {
                Ok(mut log) => log.start(name.clone(), received, total),
                Err(_) => return Ok(()),
            };

            let progress_data = downloads.clone();
            let progress = BytesReceivedChangedEventHandler::create(Box::new(move |sender, _| {
                if let Some(operation) = sender {
                    let (received, total) = counters(&operation);
                    if let Ok(mut log) = progress_data.0.lock() {
                        if let Some(item) = log.items.iter_mut().find(|item| item.id == id) {
                            item.received_bytes = received;
                            item.total_bytes = total;
                        }
                    }
                }
                Ok(())
            }));
            let completion_data = downloads.clone();
            let state_changed = StateChangedEventHandler::create(Box::new(move |sender, _| {
                let Some(operation) = sender else { return Ok(()); };
                let mut state = COREWEBVIEW2_DOWNLOAD_STATE::default();
                operation.State(&mut state)?;
                let state = match state {
                    COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED => Status::Completed,
                    COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED => Status::Interrupted,
                    _ => Status::InProgress,
                };
                let (received, total) = counters(&operation);
                let mut path = Default::default();
                let _ = operation.ResultFilePath(&mut path);
                let name = filename(&webview2_com::take_pwstr(path));
                if let Ok(mut log) = completion_data.0.lock() {
                    if let Some(item) = log.items.iter_mut().find(|item| item.id == id) {
                        item.state = state;
                        item.received_bytes = received;
                        item.total_bytes = total;
                        if let Some(name) = name { item.name = name; }
                    }
                }
                Ok(())
            }));
            let _ = operation.add_BytesReceivedChanged(&progress, &mut 0);
            let _ = operation.add_StateChanged(&state_changed, &mut 0);

            // Keep at most one dialog pending so a page cannot pile up overlapping prompts.
            if PENDING_SAVE.with(|pending| pending.borrow().is_some()) {
                args.SetCancel(true)?;
                return Ok(());
            }
            let deferral = match args.GetDeferral() {
                Ok(deferral) => deferral,
                Err(_) => {
                    args.SetCancel(true)?;
                    return Ok(());
                }
            };
            PENDING_SAVE.with(|pending| {
                *pending.borrow_mut() = Some(PendingSave { id, args, deferral });
            });

            let mut dialog = app.dialog().file()
                .set_parent(&parent)
                .set_title("Save download as")
                .set_file_name(name);
            if let Some(directory) = default_path.parent().filter(|path| path.is_absolute() && path.is_dir()) {
                dialog = dialog.set_directory(directory);
            }
            let dispatch = app.clone();
            dialog.save_file(move |selection| {
                let selected = selection.and_then(|file| file.into_path().ok());
                // COM arguments and the deferral never leave their apartment.
                let _ = dispatch.run_on_main_thread(move || finish_save(id, selected));
            });
            Ok(())
        }));
        let _ = core.add_DownloadStarting(&starting, &mut 0);
    })
}

#[cfg(windows)]
struct PendingSave {
    id: u64,
    args: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadStartingEventArgs,
    deferral: webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral,
}

#[cfg(windows)]
thread_local! {
    static PENDING_SAVE: std::cell::RefCell<Option<PendingSave>> = const { std::cell::RefCell::new(None) };
}

#[cfg(windows)]
fn fresh_local_file(path: &std::path::Path) -> bool {
    use std::{io::ErrorKind, path::{Component, Prefix}};
    path.is_absolute()
        && matches!(path.components().next(), Some(Component::Prefix(prefix))
            if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        && path.file_name().and_then(|name| name.to_str())
            .is_some_and(|name| !name.contains(':'))
        && path.parent().is_some_and(|dir| dir.is_dir())
        && matches!(std::fs::symlink_metadata(path), Err(err) if err.kind() == ErrorKind::NotFound)
}

#[cfg(windows)]
fn finish_save(id: u64, selected: Option<std::path::PathBuf>) {
    let pending = PENDING_SAVE.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.as_ref().is_some_and(|pending| pending.id == id) { slot.take() } else { None }
    });
    let Some(PendingSave { args, deferral, .. }) = pending else { return; };
    unsafe {
        let accepted = selected.as_deref()
            .filter(|path| fresh_local_file(path))
            .and_then(|path| path.to_str())
            .is_some_and(|path| {
                let owned = webview2_com::CoTaskMemPWSTR::from(path);
                args.SetResultFilePath(*owned.as_ref().as_pcwstr()).is_ok()
                    && args.SetHandled(true).is_ok()
            });
        if !accepted { let _ = args.SetCancel(true); }
        let _ = deferral.Complete();
    }
}

#[cfg(windows)]
unsafe fn counters(
    operation: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadOperation,
) -> (u64, Option<u64>) {
    let mut received = 0;
    let mut total = -1;
    let _ = operation.BytesReceived(&mut received);
    let known_total = operation.TotalBytesToReceive(&mut total).is_ok() && total >= 0;
    (received.max(0) as u64, known_total.then_some(total as u64))
}

#[cfg(windows)]
fn filename(path: &str) -> Option<String> {
    let name = std::path::Path::new(path).file_name()?.to_str()?;
    let display: String = name.chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .take(280)
        .collect();
    (!display.trim().is_empty()).then_some(display)
}

#[cfg(not(windows))]
pub fn watch_downloads(_page: &Webview) -> tauri::Result<()> { Ok(()) }

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    #[test]
    fn display_name_is_a_basename_and_has_no_bidi_overrides() {
        assert_eq!(filename("C:\\Downloads\\report\u{202e}.txt").as_deref(), Some("report.txt"));
        assert!(filename("").is_none());
    }
    #[test]
    fn bounded_log_favors_active_and_newest_items() {
        let mut log = DownloadLog::default();
        let active_id = log.start("active.txt".into(), 0, None);
        for i in 0..MAX_RECENT {
            log.start(format!("{i}.txt"), 1, Some(1));
            log.items.front_mut().unwrap().state = Status::Completed;
        }
        assert_eq!(log.items.len(), MAX_RECENT);
        assert!(log.items.iter().any(|entry| entry.id == active_id));
        assert_eq!(log.items.front().unwrap().name, format!("{}.txt", MAX_RECENT - 1));
    }
}