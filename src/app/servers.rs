//! AppController 社区服务器列表刷新。

use super::*;

use anyhow::Context;

#[cfg(windows)]
use windows::Win32::{
    Foundation::{GlobalFree, HANDLE},
    System::{
        DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        Ole::CF_UNICODETEXT,
    },
};

impl AppController {
    /// 在工作线程中拉取远程社区服列表。
    pub(super) fn start_refresh_servers(&mut self) {
        if self.ui.get_servers_loading() {
            return;
        }

        self.ui.set_servers_loading(true);
        self.ui.set_server_status_text(
            self.tr(
                "服务器列表：刷新中...",
                "Server list: refreshing...",
                "サーバー一覧: 更新中...",
            )
            .into(),
        );
        let tx = self.tx.clone();
        thread::spawn(move || match fetch_servers() {
            Ok(rows) => {
                let _ = tx.send(AppMessage::ServerRows(rows));
            }
            Err(error) => {
                let _ = tx.send(AppMessage::ServerRowsFailed(error.to_string()));
            }
        });
    }

    /// 复制单行服务器地址。剪贴板写入很短，留在 UI 回调中执行，失败时给出明确反馈。
    pub(super) fn copy_server_address(&mut self, address: String) {
        let Some(address) = normalize_copyable_server_address(&address) else {
            self.show_error_dialog(
                self.tr(
                    "复制服务器地址",
                    "Copy Server Address",
                    "サーバーアドレスをコピー",
                ),
                self.tr(
                    "当前行没有可复制的服务器地址。",
                    "This row has no server address to copy.",
                    "この行にはコピーできるサーバーアドレスがありません。",
                ),
            );
            return;
        };

        match copy_text_to_clipboard(&address) {
            Ok(()) => {
                self.ui.set_status_text(
                    format!(
                        "{}：{}",
                        self.tr(
                            "已复制服务器地址",
                            "Server address copied",
                            "サーバーアドレスをコピーしました",
                        ),
                        address
                    )
                    .into(),
                );
                self.append_log(&format!(
                    "[{}] 已复制服务器地址：{}",
                    core::now_text(),
                    address
                ));
            }
            Err(error) => {
                self.append_log(&format!(
                    "[{}] 复制服务器地址失败：{}",
                    core::now_text(),
                    error
                ));
                self.show_error_dialog(
                    self.tr(
                        "复制服务器地址失败",
                        "Failed to Copy Server Address",
                        "サーバーアドレスのコピーに失敗",
                    ),
                    &error.to_string(),
                );
            }
        }
    }
}

fn normalize_copyable_server_address(address: &str) -> Option<String> {
    let address = address.trim();
    let (host, port) = address.rsplit_once(':')?;
    let host = host.trim();
    if host.is_empty() || host == "-" || host.contains(char::is_whitespace) {
        return None;
    }

    let port = port.trim().parse::<u16>().ok().filter(|port| *port != 0)?;
    Some(format!("{host}:{port}"))
}

#[cfg(windows)]
struct ClipboardGuard;

#[cfg(windows)]
impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        let _ = unsafe { CloseClipboard() };
    }
}

#[cfg(windows)]
fn copy_text_to_clipboard(text: &str) -> Result<()> {
    let wide_text = text
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>();
    let byte_len = wide_text
        .len()
        .checked_mul(std::mem::size_of::<u16>())
        .context("剪贴板文本过长")?;

    unsafe {
        OpenClipboard(None).context("打开系统剪贴板失败")?;
        let _clipboard = ClipboardGuard;
        EmptyClipboard().context("清空系统剪贴板失败")?;

        let memory = GlobalAlloc(GMEM_MOVEABLE, byte_len).context("分配剪贴板内存失败")?;
        let locked = GlobalLock(memory).cast::<u16>();
        if locked.is_null() {
            let _ = GlobalFree(Some(memory));
            bail!("锁定剪贴板内存失败");
        }

        std::ptr::copy_nonoverlapping(wide_text.as_ptr(), locked, wide_text.len());
        let _ = GlobalUnlock(memory);

        let handle = HANDLE(memory.0);
        match SetClipboardData(u32::from(CF_UNICODETEXT.0), Some(handle)) {
            Ok(_) => Ok(()),
            Err(error) => {
                let _ = GlobalFree(Some(memory));
                Err(error).context("写入系统剪贴板失败")
            }
        }
    }
}

#[cfg(not(windows))]
fn copy_text_to_clipboard(_text: &str) -> Result<()> {
    bail!("当前平台不支持复制到剪贴板");
}

#[cfg(test)]
mod tests {
    use super::normalize_copyable_server_address;

    #[test]
    fn accepts_host_port_addresses() {
        assert_eq!(
            normalize_copyable_server_address("  192.168.1.2:3000  ").as_deref(),
            Some("192.168.1.2:3000")
        );
        assert_eq!(
            normalize_copyable_server_address("example.org:65535").as_deref(),
            Some("example.org:65535")
        );
    }

    #[test]
    fn rejects_placeholder_or_invalid_addresses() {
        for address in [
            "",
            "-",
            "等待接口返回数据",
            "-:3000",
            "server only",
            "1.2.3.4:0",
        ] {
            assert!(normalize_copyable_server_address(address).is_none());
        }
    }
}
