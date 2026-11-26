use eframe::egui;
use std::{
    ffi::OsStr,
    fs, io,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const CHECK: &str = include_str!("check_update.ps1");
const APPLY: &str = include_str!("apply_update.ps1");
fn shell(script: &str) -> io::Result<Command> {
    let mut sys = [0u16; 32768];
    let n = unsafe {
        windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW(
            sys.as_mut_ptr(),
            sys.len() as u32,
        )
    };
    if n == 0 || n as usize >= sys.len() {
        return Err(io::Error::last_os_error());
    }
    use std::os::windows::ffi::OsStringExt;
    let exe = PathBuf::from(std::ffi::OsString::from_wide(&sys[..n as usize]))
        .join("WindowsPowerShell/v1.0/powershell.exe");
    let mut c = Command::new(exe);
    c.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(0x08000000)
        .stdin(Stdio::null());
    Ok(c)
}
struct Download {
    stage: PathBuf,
    version: String,
}
impl Drop for Download {
    fn drop(&mut self) {
        if !self.stage.as_os_str().is_empty() {
            let _ = fs::remove_dir_all(&self.stage);
        }
    }
}
fn check() -> Result<Option<Download>, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = exe.parent().ok_or("Không tìm thấy thư mục ứng dụng.")?;
    let mut stage = (0..128)
        .find_map(|i| {
            let path = root.join(format!(".taycam-update-{}-{i}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => Some(Ok(Download {
                    stage: path,
                    version: String::new(),
                })),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => None,
                Err(e) => Some(Err(e.to_string())),
            }
        })
        .ok_or("Không tạo được thư mục cập nhật.")??;
    let out = shell(CHECK)
        .map_err(|e| e.to_string())?
        .env("TCV_STAGE", &stage.stage)
        .env("TCV_VERSION", VERSION)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!(
            "Không cập nhật được. {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let result = String::from_utf8_lossy(&out.stdout);
    let ver = result.trim();
    if ver == "CURRENT" {
        return Ok(None);
    }
    if !stage.stage.join("TayCamViet.exe").is_file() {
        return Err("Gói cập nhật thiếu ứng dụng.".into());
    }
    stage.version = ver.into();
    Ok(Some(stage))
}
fn restart(d: &mut Download) -> io::Result<()> {
    let target = std::env::current_exe()?;
    let mut cmd = shell(APPLY)?;
    cmd.current_dir(target.parent().unwrap_or(Path::new(".")))
        .env("TCV_TARGET", target.as_os_str())
        .env("TCV_STAGE", &d.stage)
        .env("TCV_PARENT", std::process::id().to_string())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    d.stage = PathBuf::from(OsStr::new(""));
    Ok(())
}
#[derive(Default)]
pub struct Panel {
    job: Option<Receiver<Result<Option<Download>, String>>>,
    ready: Option<Download>,
    message: String,
}
impl Panel {
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Cập nhật Tay Cầm Việt");
        ui.label(format!("Phiên bản hiện tại · {VERSION}"));
        if let Some(job) = &self.job {
            match job.try_recv() {
                Ok(Ok(Some(d))) => {
                    self.message = format!("Đã tải và kiểm tra bản {}.", d.version);
                    self.ready = Some(d);
                    self.job = None;
                }
                Ok(Ok(None)) => {
                    self.message = "Bạn đang dùng bản mới nhất.".into();
                    self.job = None;
                }
                Ok(Err(e)) => {
                    self.message = e;
                    self.job = None;
                }
                Err(TryRecvError::Disconnected) => {
                    self.message = "Quá trình cập nhật bị gián đoạn.".into();
                    self.job = None;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        if let Some(d) = &mut self.ready {
            if ui.button("Cài và mở lại ứng dụng").clicked() {
                match restart(d) {
                    Ok(()) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(e) => self.message = format!("Không mở được trình cập nhật ({e})."),
                }
            }
        } else if ui
            .add_enabled(self.job.is_none(), egui::Button::new("Kiểm tra cập nhật"))
            .clicked()
        {
            let (tx, rx) = mpsc::channel();
            self.job = Some(rx);
            self.message = "Đang kiểm tra GitHub và tải nếu có bản mới…".into();
            thread::spawn(move || {
                let _ = tx.send(check());
            });
        }
        ui.label(&self.message);
    }
}
