#![windows_subsystem = "windows"]
mod direct;
mod driver_setup;
mod engine;
mod hidhide;
mod pad;
mod update;
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use engine::{Shared, State};
use pad::{Profile, INPUTS, OUTPUTS};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Duration,
};
const AQUA: Color32 = Color32::from_rgb(109, 225, 206);
#[derive(Serialize, Deserialize)]
struct Settings {
    profiles: Vec<Profile>,
    index: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            profiles: vec![Profile::default()],
            index: 0,
        }
    }
}
fn settings_path() -> std::io::Result<PathBuf> {
    let dir = std::env::var_os("APPDATA").ok_or(std::io::ErrorKind::NotFound)?;
    Ok(PathBuf::from(dir).join("TayCamViet").join("cau-hinh.json"))
}
impl Settings {
    fn load() -> Result<Self, String> {
        let path = settings_path().map_err(|e| e.to_string())?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let s: Self = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        if s.index >= s.profiles.len()
            || s.profiles
                .iter()
                .any(|p| p.dead > 40 || p.map.iter().any(|&i| i >= OUTPUTS.len()))
        {
            return Err("Dữ liệu hồ sơ không hợp lệ".into());
        }
        Ok(s)
    }
    fn save(&self) -> std::io::Result<()> {
        let path = settings_path()?;
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}
struct App {
    state: Shared,
    worker: Option<std::thread::JoinHandle<()>>,
    settings: Settings,
    hide: hidhide::Panel,
    updater: update::Panel,
    tab: usize,
}
impl Drop for App {
    fn drop(&mut self) {
        self.state.lock().unwrap().quit = true;
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
fn stick(ui: &mut egui::Ui, label: &str, x: u8, y: u8) {
    ui.vertical(|ui| {
        ui.strong(label);
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(88.), egui::Sense::hover());
        let c = rect.center();
        let draw = ui.painter();
        let grid = Stroke::new(1.0_f32, Color32::from_gray(83));
        draw.circle(c, 38., Color32::from_rgb(25, 32, 38), grid);
        draw.line_segment([c - Vec2::X * 38., c + Vec2::X * 38.], grid);
        draw.line_segment([c - Vec2::Y * 38., c + Vec2::Y * 38.], grid);
        draw.circle_filled(
            c + Vec2::new(x as f32 / 127.5 - 1., y as f32 / 127.5 - 1.) * 29.,
            6.,
            AQUA,
        );
        ui.small(format!("X {x}   Y {y}"));
    });
}
impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        let mut fonts = egui::FontDefinitions::default();
        if let Some(data) = std::env::var_os("WINDIR")
            .and_then(|d| fs::read(PathBuf::from(d).join("Fonts/segoeui.ttf")).ok())
        {
            fonts
                .font_data
                .insert("Segoe".into(), egui::FontData::from_owned(data).into());
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "Segoe".into());
            ctx.set_fonts(fonts);
        }
        ctx.set_visuals(egui::Visuals::dark());
        ctx.style_mut(|s| {
            s.spacing.item_spacing = Vec2::new(10., 8.);
            s.spacing.button_padding = Vec2::new(12., 6.);
            s.visuals.selection.bg_fill = Color32::from_rgb(21, 91, 86);
        });
        let mut st = State::default();
        let settings = Settings::load().unwrap_or_else(|e| {
            st.note(format!("Không đọc được hồ sơ ({e}). Đang dùng mặc định."));
            Settings::default()
        });
        st.profile = settings.profiles[settings.index].clone();
        let state = Arc::new(Mutex::new(st));
        let worker = Some(engine::start(state.clone()));
        Self {
            state,
            settings,
            worker,
            hide: Default::default(),
            updater: Default::default(),
            tab: 0,
        }
    }
    fn profiles(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("profiles")
                .selected_text(&self.settings.profiles[self.settings.index].name)
                .show_ui(ui, |ui| {
                    for (i, p) in self.settings.profiles.iter().enumerate() {
                        ui.selectable_value(&mut self.settings.index, i, &p.name);
                    }
                });
            if ui.button("Tạo bản sao").clicked() {
                let mut p = self.settings.profiles[self.settings.index].clone();
                p.name = format!("Hồ sơ {}", self.settings.profiles.len() + 1);
                self.settings.profiles.push(p);
                self.settings.index = self.settings.profiles.len() - 1;
            }
            if ui.button("Lưu hồ sơ").clicked() {
                let msg = match self.settings.save() {
                    Ok(()) => "Đã lưu hồ sơ cho lần mở sau.".into(),
                    Err(e) => format!("Lưu thất bại ({e})."),
                };
                self.state.lock().unwrap().note(msg);
            }
        });
        let p = &mut self.settings.profiles[self.settings.index];
        ui.horizontal(|ui| {
            ui.label("Tên hồ sơ");
            ui.text_edit_singleline(&mut p.name);
        });
        ui.add(
            egui::Slider::new(&mut p.dead, 0..=40)
                .suffix(" %")
                .text("Vùng chết cần analog"),
        );
        ui.separator();
        ui.label("Chọn nút Xbox tương ứng với từng nút trên DualShock 4.");
        egui::Grid::new("map")
            .striped(true)
            .min_col_width(85.)
            .show(ui, |ui| {
                for row in 0..8 {
                    for i in [row, row + 8] {
                        if i < INPUTS.len() {
                            ui.label(INPUTS[i]);
                            egui::ComboBox::from_id_salt(i)
                                .width(86.)
                                .selected_text(OUTPUTS[p.map[i]])
                                .show_ui(ui, |ui| {
                                    for (j, name) in OUTPUTS.iter().enumerate() {
                                        ui.selectable_value(&mut p.map[i], j, *name);
                                    }
                                });
                        }
                    }
                    ui.end_row();
                }
            });
        self.state.lock().unwrap().profile = p.clone();
    }
    fn devices(&mut self, ui: &mut egui::Ui) {
        let mut s = self.state.lock().unwrap();
        if s.devices.is_empty() {
            ui.add_space(36.);
            ui.vertical_centered(|ui| {
                if s.diagnostic.is_empty(){ui.heading("Đang tìm tay cầm");ui.label("Kết nối DualShock 4 qua USB hoặc Bluetooth. Ứng dụng tự quét lại.");}
                else{ui.heading("Trạng thái kết nối");ui.label(&s.diagnostic);}
                if s.denied {
                    ui.label("Thoát DS4Windows nếu đang giữ tay cầm ở chế độ độc quyền.");
                    if ui.button("Cho phép ứng dụng này trong HidHide").clicked(){
                        let msg=match hidhide::allow_current_app(){Ok(())=>"Đã cấp quyền cho đúng tệp đang chạy. Nếu vẫn bị chặn, đóng và mở lại ứng dụng.".into(),Err(e)=>format!("Không đổi được quyền HidHide ({e}). Đóng HidHide Configuration Client nếu đang mở, rồi thử lại.")};s.note(msg);s.rescan=true;
                    }
                }
                if ui.button("Quét lại").clicked(){s.rescan=true;}
            });
            return;
        }
        let ids: Vec<_> = s.devices.iter().map(|(&k, v)| (k, v.0.clone())).collect();
        ui.horizontal_wrapped(|ui| {
            for (i, (id, name)) in ids.iter().enumerate() {
                if ui
                    .add_enabled(
                        !s.requested,
                        egui::Button::new(format!("{} · {name}", i + 1))
                            .selected(s.selected == Some(*id)),
                    )
                    .clicked()
                {
                    s.selected = Some(*id)
                }
            }
        });
        let Some((_, p, ready)) = s.selected.and_then(|id| s.devices.get(&id)).cloned() else {
            return;
        };
        ui.separator();
        if !ready {
            ui.label("Đang chờ tín hiệu. Hãy bấm một nút trên tay cầm.");
        }
        ui.horizontal(|ui| {
            stick(ui, "Cần trái", p.sticks[0], p.sticks[1]);
            stick(ui, "Cần phải", p.sticks[2], p.sticks[3]);
            ui.add_space(18.);
            ui.vertical(|ui| {
                for (i, name) in ["L2", "R2"].iter().enumerate() {
                    ui.label(*name);
                    ui.add(
                        egui::ProgressBar::new(p.triggers[i] as f32 / 255.)
                            .desired_width(160.)
                            .show_percentage(),
                    );
                }
            });
        });
        ui.separator();
        ui.strong("Nút đang bấm");
        ui.horizontal_wrapped(|ui| {
            for (i, name) in INPUTS.iter().enumerate() {
                let color = if p.down[i] { AQUA } else { Color32::GRAY };
                ui.label(RichText::new(*name).color(color));
            }
        });
        ui.add_space(12.);
        let label = if s.requested {
            "Tắt giả lập Xbox 360"
        } else {
            "Bật giả lập Xbox 360"
        };
        if ui.add_enabled(ready, egui::Button::new(label)).clicked() {
            s.requested = !s.requested;
        }
        ui.label(format!("Hồ sơ đang dùng · {}", s.profile.name));
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(33));
        egui::TopBottomPanel::top("head").show(ctx, |ui| {
            ui.add_space(8.);
            ui.horizontal(|ui| {
                ui.heading(RichText::new("Tay Cầm Việt").color(AQUA));
                ui.small("DualShock 4 · v0.5");
            });
            ui.add_space(5.);
            ui.horizontal(|ui| {
                for (i, t) in ["Tay cầm", "Hồ sơ nút", "HidHide", "Nhật ký", "Cập nhật"]
                    .iter()
                    .enumerate()
                {
                    ui.selectable_value(&mut self.tab, i, *t);
                }
            });
            ui.add_space(4.);
        });
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            let s = self.state.lock().unwrap();
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    AQUA,
                    if s.active {
                        "Xbox ảo đang bật"
                    } else {
                        "Xbox ảo đang tắt"
                    },
                );
                ui.separator();
                ui.label(if s.message.is_empty() {
                    "Sẵn sàng"
                } else {
                    &s.message
                });
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(10.);
                match self.tab {
                    0 => self.devices(ui),
                    1 => self.profiles(ui),
                    2 => self.hide.ui(ui, &self.state),
                    4 => self.updater.ui(ui),
                    _ => {
                        ui.heading("Nhật ký kết nối");
                        let s = self.state.lock().unwrap();
                        if s.log.is_empty() {
                            ui.label("Chưa có sự kiện.");
                        }
                        for msg in s.log.iter().rev() {
                            ui.label(msg);
                        }
                    }
                }
            });
        });
    }
}
fn main() -> eframe::Result<()> {
    if driver_setup::handle_command() {
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([820., 565.])
            .with_min_inner_size([540., 400.]),
        ..Default::default()
    };
    eframe::run_native(
        "Tay Cầm Việt",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
