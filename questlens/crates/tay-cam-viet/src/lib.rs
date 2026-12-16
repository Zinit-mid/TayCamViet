use std::{
    io,
    process::{Child, Command},
    sync::Mutex,
};

#[path = "../../../../src/pad.rs"]
pub mod pad;

#[derive(Default)]
pub struct Controller(Mutex<Option<Child>>);
impl Controller {
    pub fn launch(&self) -> io::Result<bool> {
        let mut child = self
            .0
            .lock()
            .map_err(|_| io::Error::other("Khóa tay cầm bị lỗi"))?;
        if let Some(c) = child.as_mut() {
            if c.try_wait()?.is_none() {
                return Ok(false);
            }
        }
        let path = std::env::current_exe()?.with_file_name("TayCamViet.exe");
        *child = Some(Command::new(path).spawn()?);
        Ok(true)
    }
}
