#![windows_subsystem = "windows"]
mod design;
mod direct;
mod driver_setup;
mod engine;
mod hidhide;
mod generic_hid;
mod pad;
mod tester;
mod tray;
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
    tray: tray::Tray,
    logo: egui::TextureHandle,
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
        design::theme(ctx);
        let icon = design::icon();
        let logo = ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied([64, 64], &icon.rgba), Default::default());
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
            tray: tray::Tray::new(ctx.clone()),
            logo,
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
            if ui.add(design::primary("Lưu hồ sơ")).clicked() {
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
        ui.label("Chọn nút Xbox tương ứng với từng đầu vào.");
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
            design::controller(ui, None);
            ui.vertical_centered(|ui| {
                if s.diagnostic.is_empty(){ui.heading("Đang tìm tay cầm");ui.label("Kết nối tay cầm qua USB, Bluetooth hoặc đầu thu tương thích Windows.");}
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
        let Some((name, p, ready)) = s.selected.and_then(|id| s.devices.get(&id)).cloned() else {
            return;
        };
        ui.separator();
        design::controller(ui, ready.then_some(&p));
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
            for i in 0..INPUTS.len() {
                let color = if p.down[i] { AQUA } else { Color32::GRAY };
                ui.label(RichText::new(pad::input_name(&name, i)).color(color));
            }
        });
        ui.add_space(12.);
        let label = if s.requested {
            "Tắt giả lập Xbox 360"
        } else {
            "Bật giả lập Xbox 360"
        };
        let native_xinput = s.selected.is_some_and(engine::is_xinput);
        if native_xinput {
            ui.label("Tay cầm đã dùng XInput trực tiếp trong game.");
        }
        if !native_xinput && ui.add_enabled(ready, design::primary(label)).clicked() {
            s.requested = !s.requested;
        }
        ui.label(format!("Hồ sơ đang dùng · {}", s.profile.name));
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(33));
        self.updater.poll(ctx);
        egui::TopBottomPanel::top("app_update")
            .frame(egui::Frame::new().fill(design::SIDE).inner_margin(10))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    self.updater.button(ui);
                    if ui.button("Ẩn xuống khay").clicked() {
                        self.tray.hide_to_tray(ctx);
                    }
                    if !self.updater.status().is_empty() {
                        ui.label(self.updater.status());
                    }
                });
            });
        let compact = ctx.screen_rect().width() < 780.;
        if compact {
            egui::TopBottomPanel::top("compact-nav")
                .frame(egui::Frame::new().fill(design::SIDE).inner_margin(9))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.image((self.logo.id(), egui::vec2(28., 28.)));
                        ui.strong("Tay Cầm Việt");
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.;
                        design::nav(ui, &mut self.tab, true);
                    });
                });
        } else {
            egui::SidePanel::left("navigation").resizable(false).exact_width(188.)
                .frame(egui::Frame::new().fill(design::SIDE).inner_margin(14))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.image((self.logo.id(), egui::vec2(34., 34.)));
                        ui.label(RichText::new("Tay Cầm Việt").size(19.).strong());
                    });
                    ui.add_space(22.);
                    design::nav(ui, &mut self.tab, false);
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                        ui.small(format!("Phiên bản {}", env!("CARGO_PKG_VERSION")));
                    });
                });
        }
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
        egui::CentralPanel::default().frame(egui::Frame::new().fill(design::BG).inner_margin(if compact { 12 } else { 24 })).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if matches!(self.tab, 0 | 1 | 5) {
                    ui.label(RichText::new(design::PAGES[self.tab]).size(29.).strong());
                }
                design::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                match self.tab {
                    0 => self.devices(ui),
                    1 => self.profiles(ui),
                    2 => self.hide.ui(ui, &self.state),
                    4 => self.updater.ui(ui),
                    5 => tester::show(ui, &self.state),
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
        });
    }
}
fn main() -> eframe::Result<()> {
    if driver_setup::handle_command() {
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(design::icon())
            .with_inner_size([970., 720.])
            .with_min_inner_size([540., 400.]),
        ..Default::default()
    };
    eframe::run_native(
        "Tay Cầm Việt",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
